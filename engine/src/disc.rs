// SPDX-License-Identifier: MPL-2.0
//! The game read straight from the user's ISO: the ISO 9660 file system, the CRI CPK archive `rom/rom.cpk` (its
//! `@UTF` tables, ITOC and GTOC) and CRILAYLA-compressed files ([file-system.md](../../docs/file-system.md)).

use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::sync::Mutex;

pub struct Iso(Mutex<File>);

fn le32(d: &[u8], at: usize) -> u64 {
    u32::from_le_bytes(d[at..at + 4].try_into().unwrap()) as u64
}

impl Iso {
    pub fn open(path: &str) -> std::io::Result<Iso> {
        Ok(Iso(Mutex::new(File::open(path)?)))
    }

    pub fn read(&self, at: u64, len: usize) -> std::io::Result<Vec<u8>> {
        let mut f = self.0.lock().unwrap();
        // Sizes come from the file itself, so a broken ISO could ask for gigabytes: refuse before reserving them.
        if at.saturating_add(len as u64) > f.metadata()?.len() {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        f.seek(SeekFrom::Start(at))?;
        let mut b = vec![0; len];
        f.read_exact(&mut b)?;
        Ok(b)
    }

    /// A file's byte offset and size by its path (`PSP_GAME/USRDIR/rom/rom.cpk`), walking the directories from the
    /// primary volume descriptor's root record (sector 16, +156).
    pub fn find(&self, path: &str) -> Option<(u64, u64)> {
        let pvd = self.read(16 * 2048, 2048).ok()?;
        if &pvd[1..6] != b"CD001" {
            return None;
        }
        let (mut lba, mut size) = (le32(&pvd, 158), le32(&pvd, 166));
        for part in path.split('/') {
            let dir = self.read(lba * 2048, size as usize).ok()?;
            let mut pos = 0;
            let mut hit = None;
            while pos + 33 < dir.len() {
                let len = dir[pos] as usize;
                if len == 0 {
                    pos = (pos / 2048 + 1) * 2048; // records never cross a sector
                    continue;
                }
                let name = dir.get(pos + 33..pos + 33 + dir[pos + 32] as usize)?;
                let name = name.split(|&c| c == b';').next().unwrap();
                if name.eq_ignore_ascii_case(part.as_bytes()) {
                    hit = Some((le32(&dir, pos + 2), le32(&dir, pos + 10)));
                    break;
                }
                pos += len;
            }
            (lba, size) = hit?;
        }
        Some((lba * 2048, size))
    }
}

/// A value of a `@UTF` table: integers (signed types sign-extended, floats as their bits), strings, data.
#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    Int(i64),
    Str(String),
    Data(Vec<u8>),
}

/// A `@UTF` table (big-endian): column names and rows.
pub struct Table {
    names: Vec<String>,
    pub rows: Vec<Vec<Val>>,
}

impl Table {
    pub fn get(&self, row: usize, col: &str) -> Option<&Val> {
        let c = self.names.iter().position(|n| n == col)?;
        self.rows.get(row)?.get(c)
    }
    pub fn int(&self, row: usize, col: &str) -> Option<i64> {
        match self.get(row, col)? {
            Val::Int(v) => Some(*v),
            _ => None,
        }
    }
    pub fn data(&self, row: usize, col: &str) -> Option<&[u8]> {
        match self.get(row, col)? {
            Val::Data(d) => Some(d),
            _ => None,
        }
    }

    /// "@UTF", the size, then the offsets (from +8) of the rows, strings and data, the name, the column count
    /// (u16), the row length (u16) and the row count; the columns follow at +32. A column is a flags byte (storage
    /// 0x10 zero, 0x30 one value for all rows, held in the column, 0x50 per row; type in the low nibble) and its
    /// name's offset.
    pub fn parse(p: &[u8]) -> Option<Table> {
        let be = |at: usize, n: usize| -> Option<u64> {
            Some(p.get(at..at + n)?.iter().fold(0, |v, &b| v << 8 | b as u64))
        };
        if p.get(..4)? != b"@UTF" {
            return None;
        }
        let rows_at = be(8, 4)? as usize + 8;
        let strings = be(12, 4)? as usize + 8;
        let data = be(16, 4)? as usize + 8;
        let (cols, row_len, nrows) = (be(24, 2)?, be(26, 2)? as usize, be(28, 4)? as usize);
        let string = |at: usize| -> Option<String> {
            let s = p.get(strings + at..)?;
            let end = s.iter().position(|&c| c == 0)?;
            Some(String::from_utf8_lossy(&s[..end]).into_owned())
        };
        // a value of type t at `at`, and its size
        let value = |t: u8, at: usize| -> Option<(Val, usize)> {
            let int = |n: usize, signed: bool| -> Option<(Val, usize)> {
                let v = be(at, n)?;
                let sh = 64 - 8 * n as u32;
                let v = if signed && sh > 0 {
                    ((v << sh) as i64) >> sh
                } else {
                    v as i64
                };
                Some((Val::Int(v), n))
            };
            match t {
                0 | 1 => int(1, t == 1),
                2 | 3 => int(2, t == 3),
                4 | 5 => int(4, t == 5),
                6 | 7 => int(8, t == 7),
                8 => int(4, false),
                0xA => Some((Val::Str(string(be(at, 4)? as usize)?), 4)),
                0xB => {
                    let (o, n) = (be(at, 4)? as usize, be(at + 4, 4)? as usize);
                    Some((Val::Data(p.get(data + o..data + o + n)?.to_vec()), 8))
                }
                _ => None,
            }
        };
        let mut pos = 32;
        let mut columns = vec![]; // (flags, name, the value of a 0x30 column)
        for _ in 0..cols {
            let mut flags = *p.get(pos)?;
            if flags == 0 {
                pos += 3;
                flags = *p.get(pos)?;
            }
            let name = string(be(pos + 1, 4)? as usize)?;
            pos += 5;
            let mut constant = None;
            if flags & 0xF0 == 0x30 {
                let (v, n) = value(flags & 0xF, pos)?;
                constant = Some(v);
                pos += n;
            }
            columns.push((flags, name, constant));
        }
        let mut rows = vec![];
        for r in 0..nrows {
            let mut at = rows_at + r * row_len;
            let mut row = vec![];
            for (flags, _, constant) in &columns {
                row.push(match flags & 0xF0 {
                    0x30 => constant.clone()?,
                    0x50 => {
                        let (v, n) = value(flags & 0xF, at)?;
                        at += n;
                        v
                    }
                    _ => Val::Int(0),
                });
            }
            rows.push(row);
        }
        Some(Table {
            names: columns.into_iter().map(|c| c.1).collect(),
            rows,
        })
    }
}

/// A CPK archive inside the ISO: its files by ID (offset in the ISO, stored size) and each file's GTOC group.
pub struct Cpk {
    files: HashMap<u32, (u64, usize)>,
    pub groups: HashMap<u32, String>,
}

impl Cpk {
    /// The archive at byte `at` of the ISO. Its header and tables are packets: a 4-character tag, a word, the
    /// packet's size (u64, little-endian), then the `@UTF` table (not encrypted in this game). The TOC lists the
    /// files (FileOffset from the TOC's own offset, FileSize; names empty); the ITOC gives each ID its TOC row
    /// (TocIndex). An archive without a TOC lists its files in the ITOC alone.
    pub fn open(iso: &Iso, at: u64) -> Option<Cpk> {
        let packet = |off: u64, tag: &[u8]| -> Option<Table> {
            let h = iso.read(at + off, 16).ok()?;
            if &h[..4] != tag {
                return None;
            }
            let size = u64::from_le_bytes(h[8..16].try_into().unwrap()) as usize;
            Table::parse(&iso.read(at + off + 16, size).ok()?)
        };
        let hdr = packet(0, b"CPK ")?;
        let off = |col| hdr.int(0, col).map(|v| v as u64);
        let itoc = packet(off("ItocOffset")?, b"ITOC")?;
        let mut files = HashMap::new();
        let Some(toc_at) = off("TocOffset").filter(|&t| t > 0) else {
            // no TOC (exrom.cpk): the ITOC's DataL (sizes < 64 KiB) and DataH tables give each ID its size, and the
            // files follow ContentOffset in ID order, each padded to Align
            let mut sized = vec![];
            for part in ["DataL", "DataH"] {
                let t = Table::parse(itoc.data(0, part)?)?;
                for r in 0..t.rows.len() {
                    sized.push((t.int(r, "ID")? as u32, t.int(r, "FileSize")? as u64));
                }
            }
            sized.sort();
            let (mut pos, align) = (off("ContentOffset")?, off("Align")?.max(1));
            for (id, size) in sized {
                files.insert(id, (at + pos, size as usize));
                pos += size.div_ceil(align) * align;
            }
            return Some(Cpk {
                files,
                groups: HashMap::new(),
            });
        };
        let toc = packet(toc_at, b"TOC ")?;
        for r in 0..itoc.rows.len() {
            let row = itoc.int(r, "TocIndex")? as usize;
            let (pos, size) = (
                toc.int(row, "FileOffset")? as u64,
                toc.int(row, "FileSize")?,
            );
            files.insert(
                itoc.int(r, "ID")? as u32,
                (at + toc_at + pos, size as usize),
            );
        }
        // GTOC: a group's Child is its first Fdata row; an Fdata row's Child is a row of the ID-sorted ITOC
        let mut groups = HashMap::new();
        if let Some(g) = off("GtocOffset").filter(|&g| g as i64 > 0) {
            let gtoc = packet(g, b"GTOC")?;
            let gd = Table::parse(gtoc.data(0, "Gdata")?)?;
            let fd = Table::parse(gtoc.data(0, "Fdata")?)?;
            let mut ids: Vec<u32> = files.keys().copied().collect();
            ids.sort();
            let starts: Vec<usize> = (2..gd.rows.len())
                .map(|r| gd.int(r, "Child").map(|c| c as usize))
                .chain([Some(fd.rows.len())])
                .collect::<Option<_>>()?;
            for (k, w) in starts.windows(2).enumerate() {
                let Some(Val::Str(name)) = gd.get(k + 2, "Gname") else {
                    return None;
                };
                for i in w[0]..w[1] {
                    let row = usize::try_from(fd.int(i, "Child")?).ok();
                    if let Some(&id) = row.and_then(|r| ids.get(r)) {
                        groups.insert(id, name.clone());
                    }
                }
            }
        }
        Some(Cpk { files, groups })
    }

    pub fn ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.files.keys().copied()
    }

    /// File `id`, decompressed.
    pub fn file(&self, iso: &Iso, id: u32) -> Option<Vec<u8>> {
        let &(at, size) = self.files.get(&id)?;
        let d = iso.read(at, size).ok()?;
        Some(if d.starts_with(b"CRILAYLA") {
            crilayla(&d)?
        } else {
            d
        })
    }

    /// The first `n` (at most 0x100) bytes of file `id`, without decompressing it: a CRILAYLA file keeps its first
    /// 0x100 bytes as they are, after the compressed data.
    pub fn head(&self, iso: &Iso, id: u32, n: usize) -> Option<Vec<u8>> {
        let &(at, size) = self.files.get(&id)?;
        let h = iso.read(at, 16.min(size)).ok()?;
        if h.len() < 16 || !h.starts_with(b"CRILAYLA") {
            return iso.read(at, n.min(size)).ok();
        }
        iso.read(at + 0x10 + le32(&h, 12), n.min(0x100)).ok()
    }
}

/// CRILAYLA: "CRILAYLA", the size without its first 0x100 bytes, the compressed data's size; the compressed data
/// from +0x10, then the first 0x100 bytes as they are. The data is read bit by bit (high bit first) from its last
/// byte down and fills the output from its end down: 1 + 13 bits is a copy (distance + 3; length 3 plus fields of
/// 2, 3, 5 and then 8 bits, each read while the one before was all ones), 0 + 8 bits a byte.
pub fn crilayla(d: &[u8]) -> Option<Vec<u8>> {
    d.get(..0x10)?;
    let (size, packed) = (le32(d, 8) as usize, le32(d, 12) as usize);
    let src = d.get(0x10..0x10 + packed)?;
    let mut out = vec![0u8; size + 0x100];
    out[..0x100].copy_from_slice(d.get(0x10 + packed..0x10 + packed + 0x100)?);
    let (mut byte, mut cur, mut left) = (src.len(), 0u8, 0);
    let mut bits = |n: u32| -> Option<usize> {
        let mut v = 0;
        for _ in 0..n {
            if left == 0 {
                byte = byte.checked_sub(1)?;
                (cur, left) = (src[byte], 8);
            }
            v = v << 1 | (cur >> 7) as usize;
            (cur, left) = (cur << 1, left - 1);
        }
        Some(v)
    };
    let mut pos = out.len();
    while pos > 0x100 {
        if bits(1)? == 1 {
            let dist = bits(13)? + 3;
            let mut len = 3;
            for n in [2, 3, 5].into_iter().chain(std::iter::repeat(8)) {
                let v = bits(n)?;
                len += v;
                if v != (1 << n) - 1 {
                    break;
                }
            }
            for _ in 0..len.min(pos - 0x100) {
                pos -= 1;
                out[pos] = *out.get(pos + dist)?;
            }
        } else {
            pos -= 1;
            out[pos] = bits(8)? as u8;
        }
    }
    Some(out)
}

/// The extension the patch tool's extractor gives a file by its first bytes (`guessRomExtension`); the names'
/// match against the EBOOT's lists checks it.
pub fn ext(id: u32, head: &[u8]) -> &'static str {
    if [8067, 8068, 8069].contains(&id) {
        return "png";
    }
    let magic = head.get(..4).unwrap_or(&[]);
    let known: [(&[u8], &str); 10] = [
        (b"#AMA", "ama"),
        (b"#AMB", "amb"),
        (b"#AMC", "amc"),
        (b"#AME", "ame"),
        (b"#AMM", "amm"),
        (b"#AMO", "amo"),
        (b"#AMT", "amt"),
        (b"#BSK", "bsk"),
        (b"PSMF", "pmf"),
        (b"PPHD", "phd"),
    ];
    if let Some((_, e)) = known.iter().find(|(m, _)| magic == *m) {
        return e;
    }
    // ADX: u16 0x8000 big-endian, i.e. a little-endian u16 of 0x80 whose u32 is not 0x80
    match magic {
        [0x80, 0, b, c] if [*b, *c] != [0, 0] => "adx",
        _ => "bin",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_read_past_the_end_reserves_nothing() {
        let file = Iso::open(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
        assert_eq!(file.read(0, 9).unwrap(), b"[package]");
        assert!(file.read(0, usize::MAX).is_err());
        assert!(file.read(u64::MAX, 1).is_err());
    }

    /// A @UTF table with a column of one value for all rows and a signed per-row column.
    #[test]
    fn utf_table() {
        let mut p = b"@UTF".to_vec();
        // columns at 32: A = 0x34 (all rows, u32 7), B = 0x53 (per row, s16); rows at 46, strings at 50
        for v in [0u32, 46 - 8, 50 - 8, 54 - 8, 0] {
            p.extend(v.to_be_bytes());
        }
        p.extend([0, 2, 0, 2, 0, 0, 0, 2]); // 2 columns, row length 2, 2 rows
        p.extend([0x34, 0, 0, 0, 0, 0, 0, 0, 7]);
        p.extend([0x53, 0, 0, 0, 2]);
        p.extend([0, 5, 0xFF, 0xFE]);
        p.extend(b"A\0B\0");
        let t = Table::parse(&p).unwrap();
        assert_eq!((t.int(0, "A"), t.int(1, "A")), (Some(7), Some(7)));
        assert_eq!((t.int(0, "B"), t.int(1, "B")), (Some(5), Some(-2)));
    }

    /// Literals a, b, c fill the output from its end, then a copy of 3 at distance 3 repeats them: "cbacba".
    #[test]
    fn crilayla_literals_and_copy() {
        let mut bits = vec![];
        let mut put = |v: usize, n: u32| (0..n).rev().for_each(|i| bits.push(v >> i & 1 == 1));
        for c in [b'a', b'b', b'c'] {
            put(0, 1);
            put(c as usize, 8);
        }
        put(1, 1);
        put(0, 13);
        put(0, 2);
        // the decoder reads the last byte first, high bit first
        let mut packed: Vec<u8> = bits
            .chunks(8)
            .map(|c| {
                c.iter()
                    .enumerate()
                    .fold(0, |v, (i, &x)| v | (x as u8) << (7 - i))
            })
            .collect();
        packed.reverse();
        let mut d = b"CRILAYLA".to_vec();
        d.extend(6u32.to_le_bytes());
        d.extend((packed.len() as u32).to_le_bytes());
        d.extend(&packed);
        d.extend([7u8; 0x100]);
        let out = crilayla(&d).unwrap();
        assert_eq!(
            (&out[..0x100], &out[0x100..]),
            (&[7u8; 0x100][..], &b"cbacba"[..])
        );
        assert_eq!(
            (
                ext(1, b"#AMO"),
                ext(1, &[0x80, 0, 0, 0x20]),
                ext(8067, b"x")
            ),
            ("amo", "adx", "png")
        );
    }
}
