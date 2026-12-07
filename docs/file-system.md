# How the game stores and finds its files

## Disc layout

```
PSP_GAME/SYSDIR/EBOOT.BIN        encrypted executable (decrypts to an ELF, PRX type 0xFFA0)
PSP_GAME/USRDIR/rom/rom.cpk      ~472 MB, 14,314 files: everything except the long movies
PSP_GAME/USRDIR/rom/exrom.cpk    ~367 MB, 110 files: 55 movies (.pmf) + 55 audio tracks (.adx)
PSP_GAME/USRDIR/rom/font/ESC_HGPMB.pgf   system-format font
PSP_GAME/USRDIR/MODULE/*.prx     35 library modules (hashing, RNG, PSMF player, network...)
```

The executable only contains the strings `rom/rom.cpk`, `rom/exrom.cpk` and the font path.
Every other file is found by number.

## CPK archives (CRI Middleware)

Both archives are **ID-only**. In `rom.cpk` the `TOC` lists the files with empty names (`DirName`, `FileName`), each
with `FileOffset` (from the TOC's own offset, file offset 0x800 in `rom.cpk`), `FileSize` and `ExtractSize`, and the
`ITOC` gives each file ID its TOC row (`TocIndex`). `exrom.cpk` has no `TOC` packet: its `ITOC` (file offset 0x800)
lists the files itself, in `DataL` (files under 64 KiB) and `DataH` tables, each row an `ID` and its `FileSize`.
The files follow the header's `ContentOffset` in ID order, each padded to `Align`; the engine reads them so
(`Cpk::open` in `engine/src/disc.rs`), and the movies it reads decode (test 79). In `rom.cpk` 8,579 of the 14,314 files are CRILAYLA-compressed; such a file keeps
its first 0x100 bytes as they are, after the compressed data. Extraction tools name files `IDnnnnn.ext`, guessing
the extension from the first bytes. The engine reads them in place (`engine/src/disc.rs`; test 43).

- `rom.cpk` IDs run from 0 to 14315, but **IDs 74 and 8548 do not exist**.
- `rom.cpk` also has a `GTOC` (group table). `exrom.cpk` does not.

### Groups (GTOC)

The GTOC holds three nested `@UTF` tables:

| Table | Columns | Meaning |
|---|---|---|
| `Gdata` (19 rows) | `Gname`, `Next`, `Child` | groups; row 0 is empty, row 1 is `root` |
| `Fdata` (14,331 rows) | `Aindex`, `Next`, `Child`, `SortFlink` | file links |
| `AttrData` (1 row) | `Aname`, `Align`, `Files`, `FileSize` | one attribute, alignment 2048 |

A group's `Child` is the index of its first `Fdata` row. Its rows run up to the next
group's `Child`. Each `Fdata.Child` is a **row number in the ID-sorted ITOC, not the
file ID**. Because IDs 74 and 8548 are missing, row *n* is ID *n* for *n* < 74 and
ID *n*+1 after that. Getting this wrong shifts every group by one file.

With that mapping, every one of the 14,314 files belongs to exactly one group:

| Group | Files | Content |
|---|---|---|
| `game` | 715 | shared data: 36 models (`.amo` + `.bsk` motion tables), 158 cameras, 82 bundles, effects, stage data |
| `static` | 122 | always-loaded tables: the name lists, the database |
| `menu` | 186 | menu sprites (`.ama` layouts + `.amt` textures) |
| `clip` | 3,836 | lip-sync data (`.bip`), one per battle voice line |
| `bgm` | 56 | music |
| `cmn` | 72 | shared scene sprites |
| `blk` `htg` `kan` `krn` `kym` `mem` `myo` `nad` `snb` `tub` `tuk` | 171–1,795 each | one per character: voices, motions, movies, scene sprites |

`tools/scripts/gtoc_dump.py` dumps the tables; `sort_files.groups()` turns them into `id → group`.

## Name lists

Several files in `static` are lists of original paths:

```
u32 count
count × { u32 length; char path[length] }   // NUL-padded; a few lists prefix paths with "Target/"
```

Examples: the database list (39 entries), the voice list (4,020), one motion list per model.
`DUMMY_VOICE_FILE` (no extension) is a placeholder entry. Lists contain no IDs.

## The file registry (EBOOT)

The executable holds a table of **84 pointers to arrays of file IDs**, at address
`0x174E14` (file offset `0x174ED4`). In this relocatable ELF, image base 0 and
address = file offset − `0xC0` for the first segment.

The game resolves files with one function (67 call sites):

```c
// FUN_00005fec
uint32 file_id(void *self, int category, int index) {
    return registry[category][index];
}
```

Each ID array runs parallel to one name list, entry for entry. That pairing gives the
original name of each ID. For example, category 7 is the 39-entry database array
(`SCENE_*.amb`, `scene_table_*.bin`, `scene_reaction_table_*.bin`, 13 of each). It
repeats ID 8195 exactly where the name list repeats `SCENE_HTG.amb`.

`tools/scripts/name_map.py` finds every place a name list fits an ID array. It accepts
a name only if all of these hold:

- every ID's file type agrees with the path's extension, and repeated paths repeat IDs;
- if several places fit, the one the registry points to wins;
- motion lists (all one type, so they fit almost anywhere) are tiled through the motion
  block in list-file order, each ending on a break in consecutive IDs. The tiling must
  end exactly where the model list starts, and it does;
- `rom/sound/voice/<character>/…` must be a file of that character's CPK group. This holds
  for all 4,009 character voices in the unambiguous 4,020-entry voice list.

Result: **12,383 of 14,314 files named, with 0 conflicts**. Cross-checks that used none of
the matching evidence:

- all 36 named models agree with the bone-name prefix inside the file;
- every motion folder lands in its character's CPK group;
- the 12 `SCENE_*.amb` files match the ones identified earlier from their structure alone.

The other 1,931 files are in no name list and no registry array. The code references
them by raw ID, so the game has no names for them. They are mostly extra motions,
94 cameras, menu sprites and the name lists themselves.

Costume variants share data through the registry. KYH, KYL and KYS point at KYM's motion
array, and BLP, BLU, KIS, MYG and TUU reuse other characters' files.
