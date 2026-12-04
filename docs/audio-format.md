# Audio: voices, music, ambience and sound effects

The game's sound is in `rom/sound/`:

| Folder | Files | What it is |
|---|---:|---|
| `voice/<chr>/…` | 4,760 `.adx` | voices: battle lines (`battle/B_<CHR>_NNN.adx`) and system voices (`system/S_<CHR>_…`) |
| `bgm/` | 30 `.adx` | music (`bgm00.adx`, `bgm01_efx.adx`, …) |
| `atomosphere/` | 15 `.adx` | stage ambience, `SE_<STAGE>.adx`, one per stage (the folder name is spelled so) |
| `sebank/` | 13 `.phd` + 13 `.pbd` | sound-effect banks `es_s_<bank>`: `sys`, `btl`, and one per battle character |

Decoded from the files and the EBOOT. Addresses are module addresses (base 0x08804000 at run time; EBOOT file
offset = address + 0xC0). The engine's decoders are in `engine/src/audio.rs`.

## ADX streams

All 5,070 `.adx` files are CRI ADX, encoding 3, version 4, 4 bits per sample in 18-byte frames, unencrypted (the
header's flags byte at +0x13 is 0). The header is big-endian:

```
0x00  u16  0x8000
0x02  u16  data offset − 4
0x04  u8   encoding (3)
0x05  u8   frame size (18)
0x06  u8   bits per sample (4)
0x07  u8   channels
0x08  u32  sample rate
0x0C  u32  samples per channel
0x10  u16  high-pass frequency (500)
0x12  u8   version (4)
0x13  u8   flags (0: not encrypted)
```

| Kind | Channels | Rate |
|---|---|---|
| voices | mono | 22,050 Hz (69 files: 8,000 Hz) |
| BGM | stereo | 44,100 Hz |
| ambience | mono | 44,100 Hz |

**Decoding.** Frames are interleaved by channel. Each frame holds a big-endian scale, then 32 signed 4-bit deltas,
high nibble first. Each sample is delta × scale + ((c1 · h1 + c2 · h2) >> 12), with h1 and h2 the channel's last
two samples. c1 and c2 come from the high-pass frequency and the sample rate (the standard ADX coefficients). The
engine's decoder equals ffmpeg's sample for sample on `B_TUB_052.adx`.

**Loop.** When the header has room for it (data offset ≥ 0x38), +0x24 holds `{u32 flag, start sample, start byte,
end sample, end byte}`. 26 BGM files loop, each to its last sample. `bgm00` and `bgm15`–`bgm17` do not loop.

## Sound-effect banks (`.phd` + `.pbd`)

`es_s_<bank>.phd` describes the bank; `es_s_<bank>.pbd` holds its samples. All values are little-endian s32.

```
0x00  "PPHD"   header, 0x40 bytes
0x40  "PPTN"   tones: header 0x20 (+0x14 = last tone index), then 0x60-byte tones from 0x60
      "PPVA"   samples: header 0x20 (+0x14 = last sample index), then 16-byte records
```

A tone is 24 words. Tone i is sound id i of `SE_PLAY`.

| Word | Meaning |
|---|---|
| 0 | sample index in `PPVA` |
| 5 | 127 in the tones seen; meaning not yet known |
| 8–12 | for example (3200, 64, 3200, 64, 64); word 8 varies per tone (500 and 4000 in `es_s_kym`'s first two). Meaning not yet known |
| 16, 17 | 12, 12 |
| 20, 21 | 0x800F, 0x9FE0. They look like SPU ADSR words; not yet confirmed |

A `PPVA` record is `{offset in the .pbd, sample rate, size, −1}`. An offset of −1 marks an empty record.

**Samples** are PS-ADPCM (VAG), mono. 16-byte frames: byte 0 = filter << 4 | shift, byte 1 = flags (bit 0: last
frame), then 28 samples as 4-bit values, low nibble first. The filters are (0, 0), (60, 0), (115, −52),
(98, −55), (122, −60), in 64ths. The engine rounds the prediction as (h1 · k1 + h2 · k2 + 32) >> 6; ffmpeg's
decode differs from it by up to 60 (rounding). Which rounding the PSP's SPU uses is not yet known.

## The file registry's sound categories

The [file registry](file-system.md#the-file-registry-eboot) (`FUN_00005fec`) finds sounds by category and index:

| Category | Contents |
|---|---|
| 0 | the 4,020-entry voice list (address 0x168358, EBOOT file offset 0x168418). A talk line's voice (+0x6E, [talk-lines.md](talk-lines.md)) indexes it |
| 1 | the 13 banks in pairs, `.phd` then `.pbd`: sys, btl, kym, htg, myo, kan, nad, tub, blk, krn, tuk, mem, snb |
| 29 | streams: 0–30 BGM in list order (`bgm00`, `bgm01_efx`, …; 30 is `bgm00` again); 31 + stage index the stage's `SE_<STAGE>.adx` (stage order NSP, CLS, ROU, HAI, SGT, TKS, BRD, HOS, SRE, KRM, SRM, CTY, NSM, NSN, SRN; 46 is `SE_NSP` again) |
| 30–41 | per-character system voices (seen live: category 30 index 85 = `S_KYM_047.adx`, 35 index 80 = `S_TUB_O_052.adx`) |

## How the game plays sound

- **Sound effects (`SE_PLAY`, 0x0D, `FUN_00050fc4`):** a0 is the tone, a1 picks the bank. a1 = 0 plays from
  bank 1; any other value from bank 2 + the battle side of the command's side (`FUN_0004e670`). The sound
  system holds `es_s_sys` and `es_s_btl` in banks 0 and 1 and the two characters' banks in 2 and 3.
  `FUN_000e89dc` queues `{bank, id, a counter, volume 0x7F, pan 0x40}`. Every `SE_PLAY` id in the 12 scene
  files is below its bank's tone count: character banks up to 26 of KYM's 27 and 9 of TUB's 10, the common
  bank up to 49 of `es_s_btl`'s 50.
- **BGM:** `FUN_00033198(x, index)` starts category 29 entry `index` on stream 0, at volume save data +0x11D4 /
  100. `FUN_00033520` picks a battle's index. For mode 2 (every story battle, [battle-flow.md](battle-flow.md#battle-setups)):

  | Chapter | Battle 0 | 1 | 2 | 3 |
  |---|---|---|---|---|
  | 0 | 8 (`bgm08_efx`) | | | |
  | 1 | 0x13 | 0xF | 0xB | 0x10 |
  | 2 | 0xB | 0xD | 8 | 0x11 |
  | 3 | 0xD | 0xB | 0xF | 0x13 |
  | 4 | 9 | 0xC | 0xF | 0x12 |
  | 5 | 0xB | 10 | 0xC | 0x14 |

  Chapters 1–5 come from `FUN_00034498`. The other battles (`FUN_00033be0`): 0 and 1 → 0x13, 2 → 0xE,
  3 → 0x17. Other modes use `FUN_00033a28`, by a word not yet decoded.
- **Streams:** `FUN_00010be4(obj, category, ?, index)` starts a stream (third argument not yet known). Seen
  live with category 29 (BGM), 31 (`S_HTG_O_000`–`002` at the title), 35 and 30 (system voices) and 0 (voice
  list index 4013).
- **Talk-line voices:** `VOICE_START` (0x0F) un-pauses the voice the preload pass queued
  ([scene-opcodes.md](scene-opcodes.md#sound)). No call to `FUN_00010be4` was seen during battle lines, so
  how a line's voice (+0x6E) reaches its file is not yet checked live. The engine plays category 0 entry +0x6E.
  Nearly all voiced lines use the speaker's own folder ([talk-lines.md](talk-lines.md#checked)).

## In the engine

With `--out`, a render also writes `audio.wav` (44,100 Hz, stereo, 16-bit) beside the frames
([engine.md](engine.md)). It holds:

- the talk line's voice, from the frame of `VOICE_START`, also when the command turns lip-sync off;
- the `SE_PLAY` tones, from the common bank (`es_s_btl`) or the command side's character bank;
- with `--battle`, side 0's button prompt tones, from `es_s_btl` ([battle-screen.md](battle-screen.md));
- with `--battle`, the battle's BGM from frame 0, looped.

`--window` plays the same sounds on the default sound device (`audio::Output`), each as the window draws its
frame. `--sound-tap FILE` writes what the device was handed to a WAV (test 46: a whole match without gaps, but
clipping in 204 of 402 seconds; [testing.md](testing.md)). How it sounds to a listener is not yet tested.

Sounds are placed at 30 frames per second and resampled linearly. Each bank's `.phd` and `.pbd` are read once
and kept; a tone is decoded each time it plays. Shortcuts:

- every sound plays at full volume, centred: the tones' volume and pan, the BGM volume option and the queue's
  0x7F / 0x40 are not applied. Loud passages clip (0.1 % of the samples in a 900-frame render of the tutorial; in
  110 of 199 seconds of `--battle 0:0 --seed 1 --out`'s WAV, test 46);
- `VOICE_START_TABLE` (0x44), `VOICE_STOP` and `SE_STOP` are not played;
- no stage ambience;
- in `--window` a sound starts when the window draws its frame, so up to a frame late.

ffmpeg joins the frames and the sound: `ffmpeg -framerate 30 -i frame_%05d.png -i audio.wav …` (`frame_%04d`
for a single scene).

## Checked

- **Live, 2026-12-03** (the tutorial start; [testing.md](testing.md) test 28): `FUN_00033198` was called with
  index 8, and `FUN_00010be4` with category 29, index 8. `SE_PLAY` calls passed bank argument 0 with ids 22 and
  23 (KYM's bank), 1 with ids 0–9 (TUB's) and 2 with id 4 (the common bank). `FUN_0004e670` maps argument 0 to
  sound bank 2 (side 0's character), 1 to bank 3 (side 1's) and any other value to bank 1 (`es_s_btl`).
- The ADX decoder equals ffmpeg's decode sample for sample (`B_TUB_052.adx`).

## Not yet known

- When stage ambience (category 29, 31 + stage) plays in a battle. It was not heard in the tutorial start.
- The BGM of modes other than 2 (`FUN_00033a28`'s word).
- How a talk line's voice reaches the stream, live.
- The tones' words other than 0 (volume, pan, ADSR, key range).
- The third argument of `FUN_00010be4`.
