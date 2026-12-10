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
| 8 | volume: the game plays the tone at word 8 / 8192 on each side ([Levels](#levels), tests 48–52). It varies per tone: 1500, 2000, 3200 and 4000 in `es_s_btl`, 500 to 4000 in the character banks |
| 9 | 64 in every tone of the 13 banks: a centred pan (left and right measured equal, test 49) |
| 10–12 | for example (3200, 64, 64). Meaning not yet known |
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
- **The battle code's own sound effects:** besides `SE_PLAY`, the battle code plays `es_s_btl` tones through
  `FUN_00006c4c(DAT_00174fb8, bank, id)`. Read from the code; the counts are from test 53's live match (240 s, a
  breakpoint on `FUN_00006c4c` logging the caller):

  | Tones | Function | When | Live | Engine |
  |---|---|---|---|---|
  | 0xD / 0xE, 0x11 / 0x12, + 0xF | `FUN_0003a2bc` | a card's or combo line's bar push, when the bar starts to move: for the player's side 0xD (under 300) or 0xE, against it 0x11 or 0x12; a CPU attacker's push of 300 or more adds 0xF; none for a push of 0 or a special | 38 | played |
  | 0x14 / 0x15 | `FUN_00073bb0` | a gauge set with its animation, above / below the old value | 17 | played |
  | 0x16 | `FUN_00073fd4` | a shown gauge reaching 1000 | 2 | played |
  | 0x1C | `FUN_00070e94` | the round's title and 開始, each on its second frame | 2 | played |
  | 0x17 | `FUN_0003c5dc` | a combo line starting with a next line queued, the first line too (both sides; seen live in test 55) | 0 | played, at the line's start |
  | 0x1A | `FUN_00071fdc` | 割込, a cut-in ([battle-flow.md](battle-flow.md)) | 1 | played, on frame 46 of the cut card (6 frames before the cut on frame 52; live in tests 57 and 85) |
  | 3 | `FUN_0007484c` | the player's card choice starts; stopped when it ends (a 5.2 s sample, not a loop: its 4,063 frames' flag bytes are 0, then 1, end with the repeat bit clear, then one padding frame 7; no frame has 3, loop end; read from `es_s_btl.pbd`) | 14 | in the window (test 54) |
  | 0, 1, 2, 0x13, 0xF, 0x17 | `FUN_0003f5e8` | the player's card choice: ✕ or an empty slot 0; a card of strength 300 or more 0xF (int(strength × against% / 100), before the type factor; test 61), else by matchup win 2, lose 0x13, even 1; □ starting a combo 0x17 | 14 | in the window, except ✕'s (the engine has no ✕) (test 54) |
  | bank 1 id 0; bank 0 id 0x11 | `FUN_00078278` | the hand's cursor moving; L opening the spread view | 0 (no cursor keys sent) | the cursor's in the window (test 54); no spread view |
  | 4; 0x17 / 0x19; 0x1F, 0x20; 10 / 0xB | `FUN_000722d0`, `FUN_00031438`, `FUN_0007319c`, `FUN_000724b8` | a counter's △ landing; the 12-press race's right / wrong presses, its countdown, won / lost (0x17, 0x19, 0x1F and 10 seen live in test 72) | 0 | side 0's right race presses but the 12th (0x17) and wrong face buttons (0x19), the countdown (0x1F as the race starts and at its frames 30 and 60, 0x20 at 90) and won / lost; not △'s 4 |

  `FUN_000262d8`, `FUN_0002abec` (a motion's type-7 key under 1000) and `FUN_0006fb78` (rock-paper-scissors for the
  first attacker, in a setup no table has) look unused in battles; `FUN_0006306c` plays `es_s_*` bank 2 tones 4–10
  in a mode not yet known.
- **BGM:** `FUN_00033198(x, index)` starts category 29 entry `index` on stream 0, at volume save data +0x11D4 /
  100 ([Levels](#levels)). `FUN_00033520` picks a battle's index. For mode 2 (every story battle, [battle-flow.md](battle-flow.md#battle-setups)):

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
- **The menus' BGM and a match's end:** `FUN_0009744c(n)` → `FUN_00033c28` maps n to a BGM entry: 0 → 1, 1 → 2,
  2 → 3, 3 → 4, 4 → 5, 5 → 0x1C, 7 → 0x1A, 8 → 0x1B. The menus call it with 0 as each opens, so they play entry 1,
  `bgm01_efx`. A match's end plays 0x1A after side 0's win and 0x1B after a loss (`FUN_00041534`, n = 7 / 8). A
  movie's sound replaces the BGM: it plays on stream 0 of `DAT_00176540`, the BGM's stream, which stops at once
  (`FUN_0007a784`: `FUN_00032e38(.., 0, 0)`, `FUN_00032d18`; [menus.md](menus.md#story-movies)). All read from the
  code; not compared with the game (test 80's tap has sound after a match's end, not identified as 0x1B).
- **Streams:** `FUN_00010be4(obj, category, ?, index)` starts a stream (third argument not yet known). Seen
  live with category 29 (BGM), 31 (`S_HTG_O_000`–`002` at the title), 35 and 30 (system voices) and 0 (voice
  list index 4013).
- **Talk-line voices:** `VOICE_START` (0x0F) un-pauses the voice the preload pass queued
  ([scene-opcodes.md](scene-opcodes.md#sound)). The battle's voices are loaded before the match
  (`FUN_00031a94` → `FUN_00033d28`, category 0 through `FUN_0000dec8`) and a scene's voice plays from memory
  (`FUN_000342fc` on stream 2 + role: a loaded one through vtable +0x44, `FUN_00010c50`, else +0x3C,
  `FUN_00010be4`), which is why no `FUN_00010be4` call was seen during battle lines (test 53). Voice entries
  3749–3758 and 3998–4007 are left out of the preload and stream: KYM's lines 43–52 and TUB's line 43 play
  `<CHR>_R_SPRO_001.adx`, 44.1 kHz stereo soundtracks to their `.pmf` movies (CMN scene 136) (read from the code,
  2026-12-09). The engine plays category 0 entry +0x6E. Nearly all voiced lines use the speaker's own folder
  ([talk-lines.md](talk-lines.md#checked)).

## Levels

How loud each kind of sound plays: read in the code, then measured in the game's output (test 48, 2026-12-04;
the method is in [testing.md](testing.md#headless-testing-no-window-no-sound-no-real-input)).

**The options.** Save data +0x11D0 is the sound-effect volume option, +0x11D4 the BGM's and +0x11D8 the voices'.
New save data sets all three to 100 (`FUN_0002e944` sets save words 0x474–0x476 to 100). The options menu changes them in
steps of 20 (0x14), up to 100.

**Streams.** `FUN_000eb398(volume, stream)` multiplies the volume by a master level (the float at module address
0x203368, 1.0) and turns it into ADX's units of 0.1 dB: 200 · log10(v), or −999 when v ≤ 0.0001. It passes that to
`adxt_SetOutVol` (`FUN_000fc86c`). Streams 0 and 1 take the BGM option (BGM, ambience, movies' sound and `B_KYM_370`), 2 and 3 the voice option (talk and system voices): the code around
`FUN_00032d6c` reads +0x11D4 for a stream below 2 and +0x11D8 otherwise, and the start-up calls `FUN_00033068`
with save word 0x475 for stream 0 and 0x476 for streams 2 and 3. So at the default options the BGM and the voices
play at 0 dB.

**Sound effects.** `FUN_00006cd4(v)`, called with the effect option / 100 (save +0x11D0), sets the effect channel's
volume to v · 32768 on both sides
(`FUN_000e8b08(2, l, r)`). The effect mixer thread (`FUN_000e8c60`) outputs each mixed buffer on PSP audio
channel 2 at those volumes (`FUN_0013a934(2, l, r, buf)`). `FUN_000e8b24` plays the queued effects through
`FUN_0013bf8c(…, 0x40, handle, &{volume 0x7F, pan 0x40, …})`.

**Measured.** The tutorial battle's output, recorded in PPSSPP (44,100 Hz stereo, 196 s), against the source files
the battle plays. The gain is the factor on each side that best fits the source to the recording:

| Sound | Gain a side | dB | Fit |
|---|---|---|---|
| BGM `bgm08_efx.adx` (stereo ADX) | 1.038 | +0.3 | median of 53 one-second windows, interquartile range 1.026–1.057 |
| 11 voice lines (mono ADX): `B_KYM_001`, `002`, `006`, `007`, `B_TUB_000`, `003`, `005`–`009` | 0.695–0.723 | −3.2 to −2.8 | each explains 58–80 % of its stretch once the BGM is taken out; left and right equal (`B_TUB_003`: 0.707 and 0.711) |
| `es_s_btl` tone 28 (word 8 = 2000) | 0.244 | −12.3 | explains 100 % (it plays before the BGM starts) |
| `es_s_btl` tones 19 and 22 (word 8 = 3200) | 0.388–0.389 | −8.2 | voices play over them (26–29 % explained) |
| `es_s_btl` tone 19, again (test 49) | 0.395 / 0.390 | −8.1 | 80 % once the looped BGM and the voices are taken out |
| `es_s_kym` tone 23 (word 8 = 4000) | 0.488 / 0.486 | −6.2 | 66 % once the looped BGM and the voices are taken out (test 49) |
| `es_s_kym` tone 22 (word 8 = 2500) | 0.311 / 0.311 | −10.1 | 16 % (test 49) |
| `es_s_tub` tones 9 and 8 (word 8 = 4000), tone 0 (3200) | 0.488, 0.488, 0.391 | −6.2, −8.2 | 100 % each, with the BGM and voice options at 0 (test 50) |
| `es_s_tub` tones 7 and 6 (4000) | 0.475, 0.488 | −6.5, −6.2 | 74 % and 63 % (test 50) |
| `es_s_kym` tone 23 (4000), again | 0.482 | −6.3 | 80 % (test 50) |
| `es_s_btl` tone 14 (word 8 = 1500); tones 19 and 1 (3200) | 0.183; 0.391, 0.398 | −14.8; −8.2, −8.0 | 100 %; 88 % and 84 % (test 50) |
| `es_s_sys` tone 1 (4000), tone 3 (3200) | 0.488, 0.391 | −6.2, −8.2 | 100 % each (test 51) |
| The nine other character banks (HTG, MYO, NAD, KAN, BLK, MEM, SNB, KRN, TUK), each tone queued by hand | word 8 / 8192 within 0.02: 0.122 (1000), 0.244 (2000), 0.366 (3000), 0.391 (3200), 0.488 (4000) | −18.3 to −6.2 | 71 of the 72 tones that explain at least 60 % (most 100 %); the one misfit was found at another tone's time (test 52) |

So at the default options:

- a stereo ADX stream plays at full level;
- a mono ADX stream plays centred at 1/√2 (−3 dB) on each side. Where the code applies the −3 dB is not yet known;
- a tone plays at word 8 / 8192 on each side (2000 / 8192 = 0.2441, 3200 / 8192 = 0.3906), in all 13 banks:
  word 8 = 1000 to 4000 was measured, in `es_s_btl`, `es_s_sys` and every character bank (tests 48–52);
- every sound plays centred. The effect queue's only caller passes pan 0x40, every tone's word 9 is 64, and the
  game never sets a stream's pan: `adxt_SetOutPan` (`FUN_000fcf80`, through `FUN_000fc818`) is only called by
  the ADX library itself (`FUN_000fdb1c`), which re-applies each stream's stored pans. Every fit in the table has
  equal left and right gains (pairs written L / R).

The game's own output clips too: 960 stereo frames in 44 of its 196 seconds. The RMS of its sounding seconds is
−13.5 dBFS; the 99th percentile of |sample| is 21,440.

## In the engine

With `--out`, a render also writes `audio.wav` (44,100 Hz, stereo, 16-bit) beside the frames
([engine.md](engine.md)). It holds:

- the talk line's voice, from the frame of `VOICE_START`, also when the command turns lip-sync off;
- the `SE_PLAY` tones, from the common bank (`es_s_btl`) or the command side's character bank;
- with `--battle`, side 0's button prompt tones, from `es_s_btl` ([battle-screen.md](battle-screen.md));
- with `--battle`, the battle screen's tones marked "played" in the table above (`hud::Shown`): the bar push, the
  gauges, the round title, a combo's next line and 割込 (tests 53, 55 and 85);
- with `--battle`, the battle's BGM from frame 0, looped.

`--window` plays the same sounds on the default sound device (`audio::Output`), each as the window draws its
frame. In `--menu` the window also plays BGM entry 1 on the main menu and the story list, entry 0x1A or 0x1B when a
match is over, and a movie's sound, each on the one BGM stream (`BGM` in `main.rs`): a new track stops the one before
it, at once (the game fades it over 30 frames first, `FUN_00033fbc`; not done), and a track already playing is not
restarted (whether the game restarts it is not yet read). Skipping a movie stops only the BGM stream; the other
sounds play on. `--sound-tap FILE` writes what the device was handed to a WAV (test 46: a whole match without gaps, but
clipping in 204 of 402 seconds, with every sound still at full volume; [testing.md](testing.md)). How it sounds to a listener is not yet tested.

Sounds are placed at 30 frames per second and resampled linearly. Each bank's `.phd` and `.pbd` are read once
and kept; a tone is decoded each time it plays. Shortcuts:

- each sound plays at the level measured in test 48 ([Levels](#levels)): a mono ADX at 1/√2 on each side, a
  stereo ADX at 1.0, a tone at its word 8 / 8192 (`Pcm::gain`, applied in `Voice::next`, so in `--out` and in the
  window). Every sound is centred, as in the game. The tones' ADSR and key-range words are not used, nor the
  queue's 0x7F on its own (the measured tone level holds it). The
  volume options are taken at their default, 100. `--battle 0:0 --seed 1 --out --frames 5960` still clips, less
  than at full volume: 2,687 stereo frames in 58 of 198 seconds (46,808 frames in 110 seconds at full volume), RMS
  −14.4 dBFS (−12.4), 99th percentile of |sample| 19,511 (27,589). With the battle screen's tones (test 53: 125
  sounds, 50 before) 3,602 stereo frames in 74 seconds, RMS −14.1 dBFS, 99th percentile 20,111;
- the battle screen's tones play from the engine's scene events: a gauge's tone when the scene sets it (the game
  plays a landed press's +125 with the hit), a combo line's 0x17 at its start when a next line is queued, as in the
  game (test 55); the hand's tones (the choice's start, the cursor, the card or combo chosen) play in the window
  only, as its keys are pressed (`--out` has no choice); △ plays none, as in the game (no caller of `FUN_00006c4c`
  is on the special's start; test 55); a race plays side 0's right presses but the 12th (0x17) and wrong face buttons (0x19), its countdown and
  won / lost (test 70; the game's 0x17, 0x19, 0x1F and 10 seen live in test 72);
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
- **Measured, 2026-12-04** (the tutorial battle's recorded output; tests 48–52): the BGM, voice and tone levels
  of every bank in [Levels](#levels).
- **Live, 2026-12-04** (a whole tutorial match; [testing.md](testing.md) test 53): the `es_s_btl` tones the
  battle code plays, by caller, in the table under [How the game plays sound](#how-the-game-plays-sound); the timed
  presses' tones are the ones the engine plays, on the same updates.

## Not yet known

- Stage ambience (category 29, 31 + stage) is started only by a free battle's intro and round start (`FUN_00032be0`;
  read, [battle-flow.md](battle-flow.md#the-intro)); not heard live. Story battles play a movie's sound on the same
  stream before their rounds ([menus.md](menus.md#story-movies)).
- The BGM of modes other than 2 (`FUN_00033a28`'s word).
- Which voice file a talk line plays, live (preloaded vs streamed is read from the code, not fitted to a recording; especially KYM's lines 43–52 and TUB's line 43).
- The tones' words other than 0, 8 and 9 (ADSR, key range).
- Why some character tones queued by hand do not show in the recording (test 52: 45 of 117).
- Where the code plays a mono stream at −3 dB a side.
- How the volume options below 100 sound: the code scales the effect channel linearly (option / 100) and the
  streams by 200 · log10(option / 100) in 0.1 dB, so in the same way; not yet measured.
- The third argument of `FUN_00010be4`.
- The mode in which `FUN_0006306c` plays bank 2 tones 4–10.
