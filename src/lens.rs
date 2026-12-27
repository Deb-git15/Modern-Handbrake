// Straightens a photo, brightens its corners and removes coloured edges. The numbers for the lens are prepared in photo.js.
use serde_json::Value;

const REACH: f32 = 1.25; // the lists go from the middle of the picture to this multiple of the distance to its corner

pub struct Lens {
    colours: [Vec<f32>; 3], // how far from the middle to look for red, green and blue
    light: Vec<f32>,        // how much to brighten
}

impl Lens {
    pub fn new(v: &Value) -> Option<Lens> {
        let list = |k: &str| Some(v[k].as_array()?.iter().filter_map(|n| n.as_f64()).map(|n| n as f32).collect::<Vec<_>>()).filter(|l| l.len() > 1);
        Some(Lens { colours: [list("red")?, list("green")?, list("blue")?], light: list("light")? })
    }

    // 16-bit little-endian RGB
    pub fn apply(&self, from: &[u8], w: usize, h: usize) -> Vec<u8> {
        let mut to = vec![0u8; from.len()];
        let zoom = self.zoom(w, h);
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
        let rows = h.div_ceil(threads);
        std::thread::scope(|s| {
            for (i, part) in to.chunks_mut(rows * w * 6).enumerate() {
                s.spawn(move || self.rows(from, (w, h), zoom, i * rows, part));
            }
        });
        to
    }

    // as much of the picture as fits without empty places at the edges
    fn zoom(&self, w: usize, h: usize) -> f32 {
        let side = w.min(h) as f32 / (w as f32).hypot(h as f32);
        let mut zoom = 1.0;
        for _ in 0..8 {
            let most = (0..=20).map(|i| between(&self.colours[1], (side + (1.0 - side) * i as f32 / 20.0) * zoom)).fold(0.0, f32::max);
            zoom = 1.0 / most;
        }
        zoom
    }

    fn rows(&self, from: &[u8], (w, h): (usize, usize), zoom: f32, first: usize, to: &mut [u8]) {
        let (cx, cy) = ((w as f32 - 1.0) / 2.0, (h as f32 - 1.0) / 2.0);
        let corner = (cx * cx + cy * cy).sqrt();
        let pixel = |x: i32, y: i32, c: usize| {
            let at = (y.clamp(0, h as i32 - 1) as usize * w + x.clamp(0, w as i32 - 1) as usize) * 6 + c * 2;
            u16::from_le_bytes([from[at], from[at + 1]]) as f32
        };
        for (i, out) in to.chunks_exact_mut(6).enumerate() {
            let (dx, dy) = (((i % w) as f32 - cx) * zoom, ((first + i / w) as f32 - cy) * zoom);
            let r = (dx * dx + dy * dy).sqrt() / corner;
            let light = between(&self.light, r * between(&self.colours[1], r));
            for c in 0..3 {
                let k = between(&self.colours[c], r);
                let (x, y) = (cx + dx * k, cy + dy * k);
                let (fx, fy) = (cubic(x - x.floor()), cubic(y - y.floor()));
                let (x, y) = (x.floor() as i32 - 1, y.floor() as i32 - 1);
                let v: f32 = (0..4).map(|j| fy[j] * (0..4).map(|i| fx[i] * pixel(x + i as i32, y + j as i32, c)).sum::<f32>()).sum();
                out[c * 2..c * 2 + 2].copy_from_slice(&((v * light).round().clamp(0.0, 65535.0) as u16).to_le_bytes());
            }
        }
    }
}

fn between(all: &[f32], r: f32) -> f32 {
    let at = (r / REACH * (all.len() - 1) as f32).clamp(0.0, (all.len() - 1) as f32);
    let i = (at as usize).min(all.len() - 2);
    all[i] + (all[i + 1] - all[i]) * (at - i as f32)
}

// weights of four neighbours, Catmull-Rom
fn cubic(t: f32) -> [f32; 4] {
    let (t2, t3) = (t * t, t * t * t);
    [(-t3 + 2.0 * t2 - t) / 2.0, (3.0 * t3 - 5.0 * t2 + 2.0) / 2.0, (-3.0 * t3 + 4.0 * t2 + t) / 2.0, (t3 - t2) / 2.0]
}

#[cfg(test)]
mod tests {
    use super::Lens;
    use serde_json::json;

    #[test]
    fn leaves_a_straight_picture_alone() {
        let picture: Vec<u8> = (0..40 * 30 * 3).flat_map(|i: u32| ((i * 37 % 60000) as u16).to_le_bytes()).collect();
        let same = json!([1, 1]);
        assert_eq!(Lens::new(&json!({ "red": same, "green": same, "blue": same, "light": same })).unwrap().apply(&picture, 40, 30), picture);
        assert!(Lens::new(&json!(null)).is_none());
    }

    #[test]
    fn shows_all_that_fits_and_brightens_corners() {
        let grey: Vec<u8> = (0..41 * 31 * 3).flat_map(|_| 20000u16.to_le_bytes()).collect();
        let bend = json!([1, 0.8]);
        let lens = Lens::new(&json!({ "red": bend, "green": bend, "blue": bend, "light": [1, 1.5] })).unwrap();
        let out = lens.apply(&grey, 41, 31);
        let at = |x: usize, y: usize| u16::from_le_bytes([out[(y * 41 + x) * 6], out[(y * 41 + x) * 6 + 1]]);
        assert!(at(0, 0) > 25000 && at(0, 0) < 30000 && at(20, 15) == 20000);
        // the middle of the longer side stays where it was
        let (side, zoom) = (31.0 / 41f32.hypot(31.0), lens.zoom(41, 31));
        assert!((zoom * super::between(&lens.colours[1], side * zoom) - 1.0).abs() < 0.001);
    }
}
