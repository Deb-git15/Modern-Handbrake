// Writes a comment into a finished video. HandBrakeCLI has no switch for it.
// The file is changed in place, so it needs almost no free space; what is not understood is left untouched.
use std::{
    fs::File,
    io::{Read, Result, Seek, SeekFrom, Write},
    path::Path,
};

const LIMIT: u64 = 256 << 20; // a header larger than this is not a header

/// Returns false when the file has an unexpected structure and was not changed.
/// After an error or a stop the file may be damaged.
pub fn write(path: &Path, text: &str, stopped: impl Fn() -> bool) -> Result<bool> {
    let mut f = File::options().read(true).write(true).open(path)?;
    let mut start = [0; 8];
    if f.read_exact(&mut start).is_err() {
        return Ok(false);
    }
    if start[4..] == *b"ftyp" {
        mp4(&mut f, text, stopped)
    } else if start[..4] == EBML {
        mkv(&mut f, text)
    } else {
        Ok(false)
    }
}

fn read_at(f: &mut File, at: u64, len: u64) -> Result<Vec<u8>> {
    let mut b = vec![0; len as usize];
    f.seek(SeekFrom::Start(at))?;
    f.read_exact(&mut b)?;
    Ok(b)
}

fn write_at(f: &mut File, at: u64, b: &[u8]) -> Result<()> {
    f.seek(SeekFrom::Start(at))?;
    f.write_all(b)
}

// ---------- MP4: moov > udta > meta > ilst > ©cmt > data ----------
type Kind = [u8; 4];
const CMT: Kind = *b"\xa9cmt";

fn mp4(f: &mut File, text: &str, stopped: impl Fn() -> bool) -> Result<bool> {
    let end = f.metadata()?.len();
    let (mut at, mut moov) = (0, None);
    while at + 8 <= end {
        let h = read_at(f, at, 16.min(end - at))?;
        let size = match u32::from_be_bytes(h[..4].try_into().unwrap()) {
            0 => end - at,
            1 if h.len() == 16 => u64::from_be_bytes(h[8..].try_into().unwrap()),
            n => n as u64,
        };
        if size < 8 || size > end - at {
            return Ok(false);
        }
        if h[4..8] == *b"moov" {
            moov = Some((at, size));
        }
        at += size;
    }
    let Some((at, size)) = moov.filter(|m| m.1 < LIMIT) else { return Ok(false) };
    let old = read_at(f, at, size)?;
    if old[..4] == [0, 0, 0, 1] {
        return Ok(false);
    }
    let Some(mut body) = put(&old[8..], &[*b"udta", *b"meta", *b"ilst", CMT], text) else { return Ok(false) };
    let grow = (body.len() + 8 - old.len()) as u64;
    if at + size < end && shift(&mut body, at + size, grow).is_none() {
        return Ok(false);
    }
    let new = pack(b"moov", &body);
    if at + size < end {
        // the video data follows: move it, starting from the end
        f.set_len(end + grow)?;
        let mut to = end;
        while to > at + size {
            if stopped() {
                return Err(std::io::ErrorKind::Interrupted.into());
            }
            let from = to.saturating_sub(8 << 20).max(at + size);
            let part = read_at(f, from, to - from)?;
            write_at(f, from + grow, &part)?;
            to = from;
        }
    }
    write_at(f, at, &new)?;
    Ok(true)
}

fn pack(kind: &Kind, body: &[u8]) -> Vec<u8> {
    [&(body.len() as u32 + 8).to_be_bytes(), &kind[..], body].concat()
}

// the boxes inside a box: type and where its body is
fn boxes(b: &[u8]) -> Option<Vec<(Kind, std::ops::Range<usize>)>> {
    let (mut at, mut out) = (0, Vec::new());
    while at < b.len() {
        let size = u32::from_be_bytes(b.get(at..at + 4)?.try_into().unwrap()) as usize;
        let kind = b.get(at + 4..at + 8)?.try_into().unwrap();
        if size < 8 || size > b.len() - at {
            return None;
        }
        out.push((kind, at + 8..at + size));
        at += size;
    }
    Some(out)
}

// the same boxes with the comment added at the path; missing boxes are created
fn put(b: &[u8], path: &[Kind], text: &str) -> Option<Vec<u8>> {
    let (kind, rest) = path.split_first()?;
    let inside = |old: Option<&[u8]>| -> Option<Vec<u8>> {
        if *kind == CMT {
            let mut all = [0, 0, 0, 1, 0, 0, 0, 0].to_vec(); // UTF-8, no language
            if let Some(old) = old {
                let (k, r) = boxes(old)?.into_iter().next()?;
                let was = old[r].get(8..).filter(|_| k == *b"data")?;
                if !was.is_empty() {
                    all.extend_from_slice(was); // the comment of the source stays
                    all.push(b'\n');
                }
            }
            all.extend_from_slice(text.as_bytes());
            return Some(pack(b"data", &all));
        }
        if *kind != *b"meta" {
            return put(old.unwrap_or_default(), rest, text);
        }
        // version and flags come before the boxes
        let new = [&[0; 4][..], &pack(b"hdlr", b"\0\0\0\0\0\0\0\0mdirappl\0\0\0\0\0\0\0\0\0")].concat();
        let (head, body) = old.unwrap_or(&new).split_at_checked(4)?;
        Some([head, &put(body, rest, text)?].concat())
    };
    let (mut out, mut found) = (Vec::new(), false);
    for (k, r) in boxes(b)? {
        if k == *kind && !found {
            found = true;
            out.extend(pack(&k, &inside(Some(&b[r]))?));
        } else {
            out.extend(pack(&k, &b[r]));
        }
    }
    if !found {
        out.extend(pack(kind, &inside(None)?));
    }
    Some(out)
}

// positions of the video data that move with it
fn shift(b: &mut [u8], after: u64, by: u64) -> Option<()> {
    for (k, r) in boxes(b)? {
        let b = &mut b[r];
        match &k {
            b"trak" | b"mdia" | b"minf" | b"stbl" => shift(b, after, by)?,
            b"stco" => {
                for n in b.get_mut(8..)?.chunks_exact_mut(4) {
                    let v = u32::from_be_bytes((&*n).try_into().unwrap());
                    if v as u64 >= after {
                        n.copy_from_slice(&v.checked_add(by as u32)?.to_be_bytes());
                    }
                }
            }
            b"co64" => {
                for n in b.get_mut(8..)?.chunks_exact_mut(8) {
                    let v = u64::from_be_bytes((&*n).try_into().unwrap());
                    if v >= after {
                        n.copy_from_slice(&v.checked_add(by)?.to_be_bytes());
                    }
                }
            }
            _ => {}
        }
    }
    Some(())
}

// ---------- MKV and WebM: Tags at the end, linked from the SeekHead at the start ----------
const EBML: [u8; 4] = [0x1a, 0x45, 0xdf, 0xa3];
const SEGMENT: [u8; 4] = [0x18, 0x53, 0x80, 0x67];
const SEEK_HEAD: [u8; 4] = [0x11, 0x4d, 0x9b, 0x74];
const TAGS: [u8; 4] = [0x12, 0x54, 0xc3, 0x67];

// an element with its size on 8 bytes
fn element(id: &[u8], body: &[u8]) -> Vec<u8> {
    [id, &(1 << 56 | body.len() as u64).to_be_bytes(), body].concat()
}

// a size at the start of b: the value (None = unknown) and how many bytes it takes
fn size(b: &[u8]) -> Option<(Option<u64>, usize)> {
    let n = b.first()?.leading_zeros() as usize + 1;
    let v = b.get(..n).filter(|_| n <= 8)?.iter().fold(0, |v, x| v << 8 | *x as u64) & ((1 << (7 * n)) - 1);
    Some(((v != (1 << (7 * n)) - 1).then_some(v), n))
}

fn mkv(f: &mut File, text: &str) -> Result<bool> {
    let end = f.metadata()?.len();
    let head = read_at(f, 0, end.min(64 << 10))?;
    let Some((at, segment, room)) = seek_head(&head) else { return Ok(false) };
    let (data, len) = segment; // where the content of the segment starts and how many bytes its size takes
    let known = size(&head[data - len..]).and_then(|s| s.0);
    if known.is_some_and(|n| data as u64 + n != end) {
        return Ok(false);
    }
    // players show only one comment, so the one of the source goes into it too
    let text = &match old_comment(f, &head[at.clone()], data as u64, end)? {
        Some(old) => format!("{old}\n{text}"),
        None => text.to_string(),
    };
    let name = element(&[0x45, 0xa3], b"COMMENT");
    let simple = element(&[0x67, 0xc8], &[name, element(&[0x44, 0x87], text.as_bytes())].concat());
    let tags = element(&TAGS, &element(&[0x73, 0x73], &[element(&[0x63, 0xc0], &[]), simple].concat()));

    let link = [&[0x4d, 0xbb, 0x80 | 18, 0x53, 0xab, 0x84][..], &TAGS, &[0x53, 0xac, 0x88], &(end - data as u64).to_be_bytes()].concat();
    let mut seek = element(&SEEK_HEAD, &[&head[at.clone()], &link].concat());
    let start = room.start;
    match room.len().checked_sub(seek.len()) {
        Some(0) => {}
        Some(n @ 2..=100) => seek.extend([0xec, 0x80 | (n - 2) as u8].into_iter().chain(std::iter::repeat_n(0, n - 2))),
        Some(n @ 101..) => seek.extend(element(&[0xec], &vec![0; n - 9])),
        _ => return Ok(false),
    }
    let total = end - data as u64 + tags.len() as u64;
    if known.is_some() && total >= (1 << (7 * len)) - 1 {
        return Ok(false);
    }
    write_at(f, end, &tags)?;
    write_at(f, start as u64, &seek)?;
    if known.is_some() {
        write_at(f, (data - len) as u64, &(1 << (7 * len) | total).to_be_bytes()[8 - len..])?;
    }
    Ok(true)
}

// the elements inside an element: ID and content; what cannot be read is left out
fn elements(mut b: &[u8]) -> Vec<(&[u8], &[u8])> {
    let mut out = Vec::new();
    while let Some((id, rest)) = b.first().and_then(|x| b.split_at_checked(x.leading_zeros() as usize + 1)) {
        let Some((Some(n), l)) = size(rest) else { break };
        let Some((body, next)) = rest[l..].split_at_checked(n as usize) else { break };
        out.push((id, body));
        b = next;
    }
    out
}

fn children<'a>(b: &'a [u8], id: &[u8]) -> Vec<&'a [u8]> {
    elements(b).into_iter().filter(|e| e.0 == id).map(|e| e.1).collect()
}

// the comment of the whole file from the tags that the SeekHead links to
fn old_comment(f: &mut File, links: &[u8], data: u64, end: u64) -> Result<Option<String>> {
    for link in children(links, &[0x4d, 0xbb]) {
        if children(link, &[0x53, 0xab]) != [&TAGS[..]] {
            continue;
        }
        let at = children(link, &[0x53, 0xac]).concat().iter().fold(0, |v: u64, x| v << 8 | *x as u64).saturating_add(data);
        let head = read_at(f, at.min(end), 12.min(end.saturating_sub(at)))?;
        let Some((Some(n), l)) = head.strip_prefix(&TAGS).and_then(size) else { continue };
        let at = at + 4 + l as u64;
        if n > (1 << 20).min(end.saturating_sub(at)) {
            continue;
        }
        let tags = read_at(f, at, n)?;
        for tag in children(&tags, &[0x73, 0x73]) {
            // targets with anything but their level belong to one track or chapter
            if children(tag, &[0x63, 0xc0]).iter().flat_map(|t| elements(t)).any(|e| ![[0x68, 0xca], [0x63, 0xca]].iter().any(|k| e.0 == k)) {
                continue;
            }
            for simple in children(tag, &[0x67, 0xc8]) {
                let name = children(simple, &[0x45, 0xa3]).concat().to_ascii_uppercase();
                if name == b"COMMENT" || name == b"SUMMARY" { // the engine writes the comment as SUMMARY
                    let old = String::from_utf8_lossy(&children(simple, &[0x44, 0x87]).concat()).trim_end_matches('\0').to_string();
                    return Ok(Some(old).filter(|t| !t.is_empty()));
                }
            }
        }
    }
    Ok(None)
}

type Span = std::ops::Range<usize>;
// the links in the SeekHead, (start of the segment's content, length of its size), the SeekHead with the empty space after it
fn seek_head(b: &[u8]) -> Option<(Span, (usize, usize), Span)> {
    let (n, l) = size(b.get(4..)?)?;
    let at = 4 + l + usize::try_from(n?).ok()?;
    let rest = b.get(at..)?.strip_prefix(&SEGMENT)?;
    let len = size(rest)?.1;
    let data = at + 4 + len;
    let (n, l) = size(b.get(data..)?.strip_prefix(&SEEK_HEAD)?)?;
    let mut links = data + 4 + l..data + 4 + l + usize::try_from(n?).ok()?;
    let mut end = links.end;
    if let Some(void) = b.get(end..)?.strip_prefix(&[0xec]) {
        let (n, l) = size(void)?;
        end += 1 + l + usize::try_from(n?).ok()?;
    }
    if b.get(links.clone())?.starts_with(&[0xbf, 0x84]) {
        links.start += 6; // the checksum would no longer match, it is optional
    }
    (end <= b.len() && links.start <= links.end).then_some((links, (data, len), data..end))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tagged(name: &str, bytes: &[u8]) -> (bool, Vec<u8>) {
        let p = std::env::temp_dir().join(format!("hbm-tag-{}-{name}", std::process::id()));
        std::fs::write(&p, bytes).unwrap();
        let ok = write(&p, "new", || false).unwrap();
        let out = std::fs::read(&p).unwrap();
        std::fs::remove_file(&p).unwrap();
        (ok, out)
    }

    #[test]
    fn mp4_keeps_the_old_comment_and_moves_offsets() {
        let ftyp = pack(b"ftyp", b"mp42");
        let moov = |offset: u32, extra: &[u8]| {
            let stco = pack(b"stco", &[&[0, 0, 0, 0, 0, 0, 0, 1][..], &offset.to_be_bytes()].concat());
            let trak = pack(b"trak", &pack(b"mdia", &pack(b"minf", &pack(b"stbl", &stco))));
            pack(b"moov", &[&trak, extra].concat())
        };
        let data = |t: &[u8]| pack(b"udta", &pack(b"meta", &[&[0; 4][..], &pack(b"ilst", &pack(&CMT, &pack(b"data", &[&[0, 0, 0, 1, 0, 0, 0, 0][..], t].concat())))].concat()));
        let first = |extra: &[u8]| {
            let at = ftyp.len() + moov(0, extra).len() + 8;
            [ftyp.clone(), moov(at as u32, extra), pack(b"mdat", b"picture")].concat()
        };
        assert!(tagged("a", &first(&data(b"old"))) == (true, first(&data(b"old\nnew"))));
        // no tags yet
        let (ok, out) = tagged("b", &first(b""));
        assert!(ok && out.ends_with(b"picture") && out.windows(3).any(|w| w == b"new"));
        // the header at the end: the data does not move
        let last = |t: &[u8]| [ftyp.clone(), pack(b"mdat", b"picture"), moov(20, &data(t))].concat();
        assert!(tagged("c", &last(b"old")) == (true, last(b"old\nnew")));
        // a broken file stays as it is
        let mut bad = first(b"");
        bad.truncate(bad.len() - 3);
        assert!(tagged("d", &bad) == (false, bad));
    }

    #[test]
    fn mkv_links_the_new_tags() {
        let file = |space: usize| {
            let inside = [element(&SEEK_HEAD, b""), element(&[0xec], &vec![0; space]), b"clusters".to_vec()].concat();
            [element(&EBML, b"x"), element(&SEGMENT, &inside)].concat()
        };
        let (ok, out) = tagged("e", &file(50));
        let (links, (data, _), _) = seek_head(&out).unwrap();
        assert!(ok && links.len() == 21);
        assert_eq!(size(&out[links.start + 2..]).unwrap(), (Some(18), 1)); // the link says how long it is
        let at = data + u64::from_be_bytes(out[links.end - 8..links.end].try_into().unwrap()) as usize;
        assert!(out[at..].starts_with(&TAGS) && out[..at].ends_with(b"clusters"));
        assert_eq!(size(&out[data - 8..]).unwrap().0, Some((out.len() - data) as u64));
        assert!(tagged("f", &file(3)) == (false, file(3))); // no space for the link
        // tagged once more, the first comment stays in the new one
        let (ok, twice) = tagged("g", &file(120));
        let (ok2, twice) = tagged("h", &if ok { twice } else { vec![] });
        assert!(ok2 && twice.windows(7).any(|w| w == b"new\nnew"));
    }
}
