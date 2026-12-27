// Runs a photo through an AI model (ONNX) piece by piece. It runs in its own process: stopping it, or a crash of a graphics driver, cannot take the window down.
use ort::{ep::{directml::PerformancePreference, DirectML}, session::{builder::GraphOptimizationLevel, Session}, value::Tensor};
use std::{io::Write, path::Path};

type Failure = Box<dyn std::error::Error>;

// what one pass needs to know, in the order of the program's arguments
pub struct Pass<'a> {
    pub library: &'a Path,
    pub model: &'a Path,
    pub input: &'a Path, // raw RGB, 16 bits, little endian
    pub width: usize,
    pub height: usize,
    pub output: &'a Path,
    pub grow: usize,   // how many times the model enlarges
    pub shrink: usize, // the enlarged piece is averaged down again by this number, so a small enlargement does not need gigabytes
    pub tile: usize,   // size of a piece including the margins
    pub turns: usize,  // how many flipped copies are averaged
    pub cpu: bool,
}

const MARGIN: usize = 24; // pieces overlap by this much on each side and only the middle is used, so no seams are visible

fn session(p: &Pass) -> Result<Session, Failure> {
    let env = ort::init_from(p.library)?.with_name("hbm").with_telemetry(false).build()?;
    let mut b = Session::builder(&env)?.with_optimization_level(GraphOptimizationLevel::Level3).map_err(|e| e.to_string())?;
    if !p.cpu {
        // DirectML runs on NVIDIA, AMD and Intel. A laptop with two graphics cards gets the faster one.
        b = b.with_memory_pattern(false).map_err(|e| e.to_string())?.with_parallel_execution(false).map_err(|e| e.to_string())?
            .with_execution_providers([DirectML::default().with_performance_preference(PerformancePreference::HighPerformance).build().error_on_failure()]).map_err(|e| e.to_string())?;
    }
    Ok(b.commit_from_file(p.model)?)
}

// position mirrored back into the picture
fn mirror(i: isize, n: usize) -> usize {
    let n = n as isize;
    if n == 1 {
        return 0;
    }
    let i = i.rem_euclid(2 * n - 2);
    (if i < n { i } else { 2 * n - 2 - i }) as usize
}

pub fn run(p: &Pass) -> Result<(), Failure> {
    let raw = std::fs::read(p.input)?;
    if raw.len() != p.width * p.height * 6 {
        return Err(format!("raw size {} does not match {} x {}", raw.len(), p.width, p.height).into());
    }
    let mut session = session(p)?;
    let (t, core, scale) = (p.tile, p.tile - 2 * MARGIN, p.grow / p.shrink);
    let (ow, oh) = (p.width * scale, p.height * scale);
    let mut out = vec![0u8; ow * oh * 6];
    let (cols, rows) = (p.width.div_ceil(core), p.height.div_ceil(core));
    let (mut done, all) = (0, cols * rows * p.turns);
    let stdout = std::io::stdout();
    for ty in 0..rows {
        for tx in 0..cols {
            let (x0, y0) = (tx * core, ty * core);
            let (cw, ch) = (core.min(p.width - x0) * scale, core.min(p.height - y0) * scale);
            let mut sum = vec![0f32; cw * ch * 3];
            for turn in 0..p.turns {
                let (flip_x, flip_y) = (turn & 1 == 1, turn & 2 == 2);
                let at = |v: usize, flip: bool, n: usize| if flip { n - 1 - v } else { v };
                let mut data = vec![0f32; 3 * t * t];
                for y in 0..t {
                    let sy = mirror((y0 + at(y, flip_y, t)) as isize - MARGIN as isize, p.height);
                    for x in 0..t {
                        let sx = mirror((x0 + at(x, flip_x, t)) as isize - MARGIN as isize, p.width);
                        let i = (sy * p.width + sx) * 6;
                        for c in 0..3 {
                            data[c * t * t + y * t + x] = u16::from_le_bytes([raw[i + 2 * c], raw[i + 2 * c + 1]]) as f32 / 65535.0;
                        }
                    }
                }
                let result = session.run(ort::inputs![Tensor::from_array(([1, 3, t, t], data))?])?;
                let (shape, big) = result[0].try_extract_tensor::<f32>()?;
                let bt = t * p.grow;
                if shape.len() != 4 || shape[2] as usize != bt || shape[3] as usize != bt {
                    return Err(format!("unexpected output {shape:?}").into());
                }
                let share = 1.0 / (p.shrink * p.shrink * p.turns) as f32;
                for y in 0..ch {
                    for x in 0..cw {
                        for dy in 0..p.shrink {
                            let by = at((MARGIN * p.grow) + y * p.shrink + dy, flip_y, bt);
                            for dx in 0..p.shrink {
                                let bx = at((MARGIN * p.grow) + x * p.shrink + dx, flip_x, bt);
                                for c in 0..3 {
                                    sum[(y * cw + x) * 3 + c] += big[c * bt * bt + by * bt + bx] * share;
                                }
                            }
                        }
                    }
                }
                done += 1;
                let mut line = stdout.lock();
                let _ = writeln!(line, "part {}", done as f64 / all as f64).and_then(|_| line.flush());
            }
            for y in 0..ch {
                for x in 0..cw {
                    let o = ((y0 * scale + y) * ow + x0 * scale + x) * 6;
                    for c in 0..3 {
                        let v = (sum[(y * cw + x) * 3 + c].clamp(0.0, 1.0) * 65535.0 + 0.5) as u16;
                        out[o + 2 * c..o + 2 * c + 2].copy_from_slice(&v.to_le_bytes());
                    }
                }
            }
        }
    }
    std::fs::write(p.output, out)?;
    Ok(())
}

// the arguments after "--ai"
pub fn main(a: &[String]) -> i32 {
    let n = |i: usize| a.get(i).and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
    let f = |i: usize| Path::new(a.get(i).map_or("", String::as_str));
    let pass = Pass { library: f(0), model: f(1), input: f(2), width: n(3), height: n(4), output: f(5), grow: n(6).max(1), shrink: n(7).max(1), tile: n(8).max(4 * MARGIN), turns: n(9).clamp(1, 4), cpu: n(10) == 1 };
    match run(&pass) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("error: {e}");
            1
        }
    }
}
