// Puts one HEVC picture into a HEIC file. FFmpeg can encode the picture but cannot write this container, and ImageMagick can only read it.

fn boxed(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut b = ((body.len() + 8) as u32).to_be_bytes().to_vec();
    b.extend(kind);
    b.extend(body);
    b
}

// a box with a version and flags
fn full(kind: &[u8; 4], version: u8, flags: u32, body: &[u8]) -> Vec<u8> {
    let mut b = vec![version];
    b.extend(&flags.to_be_bytes()[1..]);
    b.extend(body);
    boxed(kind, &b)
}

// the parts of a stream between the 00 00 01 marks
fn units(s: &[u8]) -> Vec<&[u8]> {
    let mut marks = Vec::new();
    let mut i = 0;
    while i + 3 <= s.len() {
        if s[i..i + 3] == [0, 0, 1] {
            marks.push(i);
            i += 3;
        } else {
            i += 1;
        }
    }
    marks.iter().enumerate().map(|(k, &m)| {
        let end = marks.get(k + 1).copied().unwrap_or(s.len());
        let unit = &s[m + 3..end];
        &unit[..unit.iter().rposition(|&b| b != 0).map_or(0, |p| p + 1)] // zeros before the next mark do not belong to the unit
    }).filter(|u| u.len() > 2).collect()
}

pub fn heic(stream: &[u8], width: u32, height: u32, icc: Option<&[u8]>) -> Option<Vec<u8>> {
    let all = units(stream);
    let kind = |u: &[u8]| (u[0] >> 1) & 0x3f;
    let set = |k: u8| all.iter().find(|u| kind(u) == k).copied();
    let sets = [(32u8, set(32)?), (33, set(33)?), (34, set(34)?)];
    // profile and level: 12 bytes after the header of the sequence set, without the 03 that is inserted after two zeros
    let mut plain = Vec::new();
    let mut zeros = 0;
    for &b in sets[1].1 {
        if zeros >= 2 && b == 3 {
            zeros = 0;
            continue;
        }
        zeros = if b == 0 { zeros + 1 } else { 0 };
        plain.push(b);
    }
    let mut config = vec![1];
    config.extend(plain.get(3..15)?);
    config.extend([0xf0, 0, 0xfc, 0xfd, 0xf8, 0xf8, 0, 0, 0x0f, 3]); // 4:2:0, 8 bits, lengths of 4 bytes, three sets
    for (k, unit) in sets {
        config.extend([0x80 | k, 0, 1]);
        config.extend((unit.len() as u16).to_be_bytes());
        config.extend(unit);
    }
    let mut data = Vec::new();
    for u in all.iter().filter(|u| kind(u) < 32) {
        data.extend((u.len() as u32).to_be_bytes());
        data.extend(*u);
    }

    let size = [width.to_be_bytes(), height.to_be_bytes()].concat();
    let mut properties = boxed(b"hvcC", &config);
    properties.extend(full(b"ispe", 0, 0, &size));
    properties.extend(full(b"pixi", 0, 0, &[3, 8, 8, 8]));
    properties.extend(boxed(b"colr", b"nclx\0\x01\0\x0d\0\x06\x80")); // sRGB, full range
    let mut uses = vec![0, 0, 0, 1, 0, 1, 4, 0x81, 2, 3, 4];
    if let Some(icc) = icc {
        properties.extend(boxed(b"colr", &[b"prof", icc].concat()));
        uses[6] = 5;
        uses.push(5);
    }
    let properties = [boxed(b"ipco", &properties), full(b"ipma", 0, 0, &uses)].concat();
    let item = full(b"infe", 2, 0, b"\0\x01\0\0hvc1\0");
    let start = boxed(b"ftyp", b"heic\0\0\0\0mif1heic");
    let meta = |at: u32| {
        let mut place = vec![0x44, 0, 0, 1, 0, 1, 0, 0, 0, 1];
        place.extend(at.to_be_bytes());
        place.extend((data.len() as u32).to_be_bytes());
        full(b"meta", 0, 0, &[
            full(b"hdlr", 0, 0, b"\0\0\0\0pict\0\0\0\0\0\0\0\0\0\0\0\0\0"),
            full(b"pitm", 0, 0, &[0, 1]),
            full(b"iloc", 0, 0, &place),
            full(b"iinf", 0, 0, &[&[0, 1][..], &item].concat()),
            boxed(b"iprp", &properties),
        ].concat())
    };
    let at = start.len() + meta(0).len() + 8;
    Some([start, meta(at as u32), boxed(b"mdat", &data)].concat())
}

#[cfg(test)]
mod tests {
    #[test]
    fn splits_the_stream() {
        assert_eq!(super::units(&[0, 0, 0, 1, 64, 1, 5, 0, 0, 1, 66, 1, 7, 0, 0, 0, 1, 68, 1, 9]), [&[64, 1, 5][..], &[66, 1, 7], &[68, 1, 9]]);
    }
}
