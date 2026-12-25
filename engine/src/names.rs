// SPDX-License-Identifier: MPL-2.0
//! The files' original paths, matched as `tools/scripts/name_map.py` does ([file-system.md](../../docs/file-system.md)):
//! the game's name-list files (u32 count, then u32 length + path) run parallel to u32 ID arrays in the decrypted
//! EBOOT. A list's array is the run of words where every ID's file type agrees with its path's extension and a
//! repeated path repeats its ID; among several, the one the file registry points to, else the one whose IDs do not
//! run on at either end. Motion lists are tiled back to back over the motion block. A name is kept when every match
//! gives it the same ID.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// The first ELF segment: file offset 0xC0 loads at address 0.
const TEXT_FILEOFF: usize = 0xC0;
/// The file range of the registry's 84 pointers to ID arrays.
const REGISTRY: (usize, usize) = (0x174ED4, 0x175024);
/// The first motion ID array.
const MOTION_BLOCK: usize = 0x171648;
const KNOWN: [&str; 12] = [
    "adx", "amm", "pmf", "ama", "amt", "amo", "bsk", "amc", "amb", "ame", "phd", "png",
];

/// A name-list file's paths, or None if it is not one.
pub fn read_list(d: &[u8]) -> Option<Vec<String>> {
    if d.len() < 12 || (&d[8..12] != b"rom/" && &d[8..12] != b"Targ") {
        return None;
    }
    let word = |at: usize| Some(u32::from_le_bytes(d.get(at..at + 4)?.try_into().ok()?) as usize);
    let (n, mut pos, mut out) = (word(0)?, 4, vec![]);
    for _ in 0..n {
        let size = word(pos)?;
        let s = d.get(pos + 4..pos + 4 + size)?;
        let s = s.split(|&c| c == 0).next().unwrap();
        let s = std::str::from_utf8(s).ok()?;
        out.push(s.strip_prefix("Target/").unwrap_or(s).to_string());
        pos += 4 + size;
    }
    (pos == d.len()).then_some(out)
}

/// A placeholder (DUMMY_VOICE_FILE): any ID, never named.
fn wild(name: &str) -> bool {
    !name.contains('.')
}

/// What a list's name asks of its ID: nothing (a placeholder), or a file extension and, for a character voice,
/// the CPK group (rom/sound/voice/<chr>/... is a file of the <chr> group).
type Want<'a> = Option<(String, Option<&'a str>)>;

struct Ctx<'a> {
    /// extension and group by file ID
    files: Vec<Option<(&'a str, &'a str)>>,
    group_names: HashSet<&'a str>,
}

impl<'a> Ctx<'a> {
    fn want<'n>(&self, name: &'n str) -> Option<(String, Option<&'n str>)> {
        if wild(name) {
            return None;
        }
        let ext = name.rsplit('.').next().unwrap().to_lowercase();
        let ext = if KNOWN.contains(&ext.as_str()) {
            ext
        } else {
            "bin".into()
        };
        let part = name.split('/').nth(3).unwrap_or("");
        let voice = name.starts_with("rom/sound/voice/") && self.group_names.contains(part);
        Some((ext, voice.then_some(part)))
    }
    fn ok(&self, wants: &[Want], ids: &[u32]) -> bool {
        wants.iter().zip(ids).all(|(want, &w)| match want {
            None => true,
            Some((ext, group)) => self
                .files
                .get(w as usize)
                .copied()
                .flatten()
                .is_some_and(|(e, g)| e == ext && group.is_none_or(|group| g == group)),
        })
    }
}

/// True if words[p..p + n] neither continues the ID before it nor runs on into the ID after it.
fn edge(words: &[u32], p: usize, n: usize) -> bool {
    // u64 so 0xFFFFFFFF + 1 matches nothing, as in name_map.py; p = 0 reads the last word, as Python's [-1] does
    let next = |w: u32| w as u64 + 1;
    let before = words[(p + words.len() - 1) % words.len()];
    let after = words.get(p + n).map_or(0, |&w| w as u64);
    words[p] as u64 != next(before) && after != next(words[p + n - 1])
}

/// Name -> file ID. `ext` and `groups` cover every file; `lists` holds the name lists by file ID.
pub fn build(
    ext: &HashMap<u32, &str>,
    groups: &HashMap<u32, String>,
    lists: &BTreeMap<u32, Vec<String>>,
    eboot: &[u8],
) -> HashMap<String, u32> {
    let mut files = vec![None; ext.keys().max().map_or(0, |&m| m as usize + 1)];
    for (&id, &e) in ext {
        files[id as usize] = Some((e, groups.get(&id).map_or("", |g| g.as_str())));
    }
    let cx = Ctx {
        files,
        group_names: groups.values().map(|g| g.as_str()).collect(),
    };
    let words: Vec<u32> = eboot
        .as_chunks::<4>()
        .0
        .iter()
        .map(|&w| u32::from_le_bytes(w))
        .collect();
    let pointers: HashSet<u32> = words[REGISTRY.0 / 4..REGISTRY.1 / 4]
        .iter()
        .copied()
        .collect();
    let mut found: BTreeMap<&str, BTreeSet<(u32, u32, usize)>> = BTreeMap::new(); // name -> (id, list, offset)
    let mut ambiguous = vec![];
    for (&lid, names) in lists {
        let n = names.len();
        if n == 0 || n > words.len() {
            continue;
        }
        let wants: Vec<Want> = names.iter().map(|nm| cx.want(nm)).collect();
        let mut hits: Vec<usize> = (0..=words.len() - n)
            .filter(|&p| {
                let ids = &words[p..p + n];
                if !cx.ok(&wants, ids) {
                    return false;
                }
                let mut seen = HashMap::new();
                names
                    .iter()
                    .zip(ids)
                    .all(|(nm, &w)| wild(nm) || *seen.entry(nm).or_insert(w) == w)
            })
            .collect();
        if hits.len() > 1 {
            // a real ID array is one the registry points to
            let pointed: Vec<usize> = hits
                .iter()
                .copied()
                .filter(|&p| {
                    (p * 4)
                        .checked_sub(TEXT_FILEOFF)
                        .is_some_and(|a| pointers.contains(&(a as u32)))
                })
                .collect();
            if pointed.len() == 1 {
                hits = pointed;
            }
        }
        if hits.len() > 1 {
            hits.retain(|&p| edge(&words, p, n));
            if hits.len() != 1 {
                ambiguous.push((lid, names[0].as_str()));
                continue;
            }
        }
        for p in hits {
            for (nm, &w) in names.iter().zip(&words[p..p + n]) {
                if !wild(nm) {
                    found.entry(nm).or_default().insert((w, lid, p * 4));
                }
            }
        }
    }
    // motion lists fit anywhere among motion IDs: tile the motion block with them, in file ID order
    let mut p = MOTION_BLOCK / 4;
    for &(lid, _) in ambiguous.iter().filter(|a| a.1.contains("/MOTION/")) {
        let names = &lists[&lid];
        let n = names.len();
        let wants: Vec<Want> = names.iter().map(|nm| cx.want(nm)).collect();
        if p + n < words.len() && cx.ok(&wants, &words[p..p + n]) && edge(&words, p, n) {
            for (nm, &w) in names.iter().zip(&words[p..p + n]) {
                found.entry(nm).or_default().insert((w, lid, p * 4));
            }
            p += n;
        }
    }
    let tiled = found
        .values()
        .flatten()
        .any(|&(_, lid, off)| lid == 8086 && off == p * 4);
    assert!(
        tiled,
        "the motion lists did not end at the model list (ID08086): is the EBOOT NPJH50605's?"
    );
    found
        .into_iter()
        .filter_map(|(nm, hits)| {
            let id = hits.first()?.0;
            hits.iter().all(|h| h.0 == id).then(|| (nm.to_string(), id))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists() {
        let mut d = 2u32.to_le_bytes().to_vec();
        for s in [&b"rom/a.amo\0\0\0"[..], b"Target/rom/b\0\0\0\0"] {
            d.extend((s.len() as u32).to_le_bytes());
            d.extend(s);
        }
        assert_eq!(read_list(&d).unwrap(), ["rom/a.amo", "rom/b"]);
        assert!(read_list(&d[..d.len() - 1]).is_none());
        // a run that continues the ID before it is not an array's start
        assert!(!edge(&[9, 4, 5, 6, 20], 2, 2) && edge(&[9, 4, 5, 6, 20], 1, 3));
        // the largest ID is not followed by 0, and a run at the end has nothing after it
        assert!(edge(&[u32::MAX, 0, 7], 1, 1) && edge(&[7, 3, 4], 1, 2));
    }
}
