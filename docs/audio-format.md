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

A file's length in seconds is samples / rate. In scene frames it is 30 times that (`audio::adx_frames`). A battle scene
waits for its voice's end by this length ([scene-opcodes.md](scene-opcodes.md#how-scenes-run)).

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

A tone is 24 words. Tone i is sound id i of `SE_PLAY`. `FUN_0013cc4c` finds tone i at `PPTN` + 0x20 +
(i − first) · 0x60 (first index at `PPTN` +0x10, last at +0x14). `FUN_0013c984` copies the words the sound library
uses; `FUN_0013c798` and `FUN_0013ef88` pass them to sceSasCore (its imports named by their NIDs). Read from the
code, 2026-12-10. In all 223 tones of the 13 banks every word but 0 and 8 holds the same value (counted in the files):

| Word | Value in every tone | Meaning |
|---|---|---|
| 0 | varies | sample index in `PPVA`; −1 makes a noise tone (then word 3 is the noise clock) |
| 1 | 0 | priority: a new tone takes a voice whose priority is not above its own (`FUN_0013f388`) |
| 2 | 0 | exclusive group 1–127: a new tone keys off the voices of its group (`FUN_0013e81c`); 0 = none |
| 3 | 0 | noise clock, for a noise tone |
| 8 | varies | volume: 1500, 2000, 3200 and 4000 in `es_s_btl`, 500 to 4000 in the character banks. `__sceSasSetVolume` gets it as left and right ([Levels](#levels)) |
| 9 | 64 | pan, centred (`FUN_0013f400`) |
| 10, 11 | 3200, 64 | the effect send's volume and pan (the other pair of `__sceSasSetVolume`). The game never sets a reverb (no call to the `RevType`, `RevEVOL` or `RevVON` imports), so the send is not heard |
| 12, 13, 14 | 64, 0, 0 | centre note, centre fine tune, fine tune: the pitch (`FUN_0013cabc`) |
| 16, 17 | 12, 12 | copied into the voice record; no reader found |
| 20, 21 | 0x800F, 0x9FE0 | `__sceSasSetSimpleADSR`: attack at once, sustain held at full level, fastest release at key off |
| 4–7, 15, 18, 19, 22, 23 | 0, 127, −1, … | not read when a tone plays |

The effect queue plays a tone at note 0x40 with `{volume 0x7F, pan 0x40, send volume 0x7F, send pan 0x40, pitch
+0}` (`FUN_000e8b24`). Note 0x40 at centre note 64 gives a pitch of 4096 · sample rate / 44,100 (integer division,
clamped to 1–0x4000): each sample plays at its own rate. `FUN_001448f8` starts sceSasCore with a grain of 32, 32
voices, output mode 0, 44,100 Hz.

A `PPVA` record is `{offset in the .pbd, sample rate, size, −1}`. An offset of −1 marks an empty record.

**Samples** are PS-ADPCM (VAG), mono. A sample here is one whole sound, made of 16-byte frames: byte 0 = filter << 4 |
shift, byte 1 = flags (bit 0: last frame), then 28 values of 4 bits, low nibble first. The filters (k1, k2) are (0, 0),
(60, 0), (115, −52), (98, −55) and (122, −60), in 64ths. The prediction for a value is (h1 · k1 + h2 · k2) >> 6, where
h1 is the decoded value before it and h2 the one before that. The two products are added first, and the sum is then
rounded down.

This rounding is measured on a real PSP. The public test
[pspautotests, `sascore/vag`](https://github.com/hrydgard/pspautotests/blob/master/tests/audio/sascore/vag.expected)
lists values that a PSP decoded. Test 103 compared 114 of them with four ways to round. Rounding the sum down gave all
114. Rounding the sum to nearest gave 3 wrong, rounding it toward zero 4, and rounding each product down on its own 2.

The engine rounds down since test 103. Before, it rounded to nearest. That changed 75 % of the values decoded from the
13 banks, by at most 96 (a value lies between −32,768 and 32,767).

The banks hold 227 samples, which use only these five filters. Each ends with a frame of flag 1 and then one of flag 7.
No other frame has a flag, so no sample loops (counted in the files, test 103).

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
- **A scene's sounds end with it.** The scene player remembers each tone that its scene started: 32 entries of {bank
  argument, tone, handle} at player +0x7EC. When the scene ends, is cut or gives way to the next one, `FUN_0004ef5c`
  stops these tones (`FUN_0004e840` → `FUN_00006c74`) and both sides' voices (`FUN_0004e988`; read from the code, test
  101). Test 101 also measured this. HTG's special plays tone 13 of HTG's bank, which is 5.1 s long, and each missed
  press cut it after 0.5 to 1.5 s.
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
  | bank 1 id 0; bank 0 id 0x11 | `FUN_00078278` | the hand's cursor moving; L opening the spread view | 0 (no cursor keys sent); test 87 sent ← → → at side 0's choice and each played bank 1 id 0 | the cursor's in the window (test 54); no spread view |
  | 4; 0x17 / 0x19; 0x1F, 0x20; 10 / 0xB | `FUN_000722d0`, `FUN_00031438`, `FUN_0007319c`, `FUN_000724b8` | a counter's △ landing; the 12-press race's right / wrong presses, its countdown, won / lost (0x17, 0x19, 0x1F and 10 seen live in test 72) | 0 | side 0's right race presses but the 12th (0x17) and wrong face buttons (0x19), the countdown (0x1F as the race starts and at its frames 30 and 60, 0x20 at 90) and won / lost; not △'s 4 |

  Other callers of `FUN_00006c4c` in battle (read from the code, 2026-12-10): `FUN_000262d8` plays stage part
  animations' tones from bank 1 (NSP, NSM, NSN, SRM;
  [stage-format.md](stage-format.md#part-list-stage_stagebin-32-bytes-per-part)), `FUN_0002abec` plays a motion's
  type-7 sound keys (24 kind-2 tones from the character's bank in the `.bsk` files;
  [motion-format.md](motion-format.md#face-keys-and-other-motion-events)), and `FUN_0006fb78` plays tone 0x17 for a
  free battle's rock-paper-scissors pick (in a setup no EBOOT table has).
- **The Shinobu viewer** (sequence 23, SEQ SHINO VIEWER, `FUN_00017ab4`): its setup names character 8 (SNB) for both
  sides, so the recorder's loader (`FUN_00056ba8` → `FUN_00006a80`) puts `es_s_snb` in banks 2 and 3. `FUN_0006306c`
  plays bank 2 tones there, while bank 2 is loaded: 4 when the clock's minute reaches 0 (`FUN_00062dd0`), 9 or 10 as △
  toggles the automatic camera (カメラ自動切替), 8, 6 or 7 on ○ (7 when the count at +0x114 is 0; `FUN_000634d4`), and 5 when □
  changes the camera (カメラ切替: `FUN_00062870` returns 0, `FUN_00062b08(obj, 1)`, `FUN_00062c08` with its sound flag). The
  automatic camera change every 300 updates calls `FUN_00062b08(obj, 0)` and plays none. At the clock's minutes 10, 30
  and 50 `FUN_00062870` returns 5 once. The viewer then only looks for another stage to show (`FUN_00067634`,
  `FUN_000676a4`; [stage-format.md](stage-format.md#hav)) and plays no tone. Read from the code, 2026-12-10; test 87
  pressed □ twice and △ once in the viewer: bank 2 tone 5 each time, then tone 9.
- **BGM:** `FUN_00033198(x, index)` starts category 29 entry `index` on stream 0, at volume save data +0x11D4 /
  100 ([Levels](#levels)). A battle asks for its music with `FUN_00032ce8(x, kind, character, fade out, fade in)`;
  `FUN_00033fbc` fades stream 0 out over the given frames, waits until it has stopped, then starts the track
  `FUN_00033520` picks, with the given fade in. Nothing checks whether the same track is already playing. Read from
  the code, 2026-12-10:

  | Kind | Track | Character | Asked for |
  |---|---|---|---|
  | 9 | the battle theme | the opponent of the player's side (setup word 2 + (word 1 = 0)) | each round's start (`FUN_00043398` step 0xF; fade out 30, in 0), so the theme starts again each round; a special's end (`FUN_0003ceec`, `FUN_0003d088`; fade out 15, in 0, then played with 15 / 15, test 86) |
  | 10 | the special theme | the special's own side (player +8) | a special's first step (`FUN_0003cdc0`), and a race's defender starting its special (`FUN_000361d8`); no fade |

  The theme also stops between two rounds. As the loser's line starts, the round's end fades stream 0 out over 30
  updates (`FUN_00044614` state 2, `FUN_00032e38`; the level falls in a straight line, `FUN_000112cc`). The next round's
  request comes in step 0xF of its set-up, one update after step 0xE brings the HUD back (read from the code,
  2026-12-20). The HUD comes back on the start line's frame 2 (tests 98 and 99), so by the code the theme starts on
  frame 3. This was not measured in the game's sound.

  `FUN_00033520(x, kind, character, resume)` picks, in this order:
  1. With the custom soundtrack on (save +0x11F4) and resume 0: the save's table at +0x11F8 (0x25 entries, −1 =
     the default), first by stage (`FUN_000337cc`, kind 9 only), then by character (`FUN_00033870`). An entry of 100
     or more plays a file of the memory stick's `MUSIC/BKM/BGM%02d` folder (`FUN_00033240`). Sequence 20 (SEQ CUSTOM
     SOUND TRACK, `FUN_000880e4`) sets the table.
  2. Mode 2 (every story battle, [battle-flow.md](battle-flow.md#battle-setups)), kind 9: by chapter and battle, below.
  3. Otherwise, also for mode 2's kind 10: `FUN_00033a28` by character:

  | Character | Kind 9 | Kind 10 |
  |---|---|---|
  | 0 KYM | 0x16 (`bgm01_2_efx`) | 0x18 (`bgm14_efx`) |
  | 1 HTG | 0xB (`bgm09_efx`) | 0x18 |
  | 2 MYO | 0xD (`bgm10_2_efx`) | 0x19 (`bgm14_2_efx`) |
  | 3 NAD | 9 (`bgm08_2_efx`) | 0x19 |
  | 4 TUB | 8 (`bgm08_efx`) | 0x18 |
  | 5 KAN | 0xC (`bgm10_efx`) | 0x19 |
  | 6 BLK | 0x14 (`bgm13_2_efx`) | 0x18 |
  | 7 MEM | 0xE (`bgm11_efx`) | 0x18 |
  | 8 SNB | 0x17 (`bgm01_3_efx`) | 0x18 |
  | 10 KRN | 0x13 (`bgm13_efx`) | 0x18 |
  | 11 TUK | 0x15 (`bgm13_3_efx`) | 0x18 |

  For mode 2's kind 9:

  | Chapter | Battle 0 | 1 | 2 | 3 |
  |---|---|---|---|---|
  | 0 | 8 (`bgm08_efx`) | | | |
  | 1 | 0x13 | 0xF | 0xB | 0x10 |
  | 2 | 0xB | 0xD | 8 | 0x11 |
  | 3 | 0xD | 0xB | 0xF | 0x13 |
  | 4 | 9 | 0xC | 0xF | 0x12 |
  | 5 | 0xB | 10 | 0xC | 0x14 |

  Chapters 1–5 come from `FUN_00034498`. The other battles (`FUN_00033be0`): 0 and 1 → 0x13, 2 → 0xE,
  3 → 0x17. A mode 2 setup with chapter and other number both −1 falls to `FUN_00033a28`. Replays repeat the
  recorded requests (`FUN_00056354` records them, `FUN_0005b8e0` plays them back). Test 86 saw them live in the
  tutorial: each round's start requested kind 9 with a 30-frame fade out (`FUN_00032ce8(x, 9, 4, 30, 0)`, from 0x43B84)
  and played entry 8; side 0's special requested kind 10 (from 0x3CE20) and played 0x18; the special's end requested
  kind 9 again with 15 (from 0x3CF44) and played 8 with a 15 / 15 fade; the lost match's end played 0x1B. The engine
  plays only the kind 9 track of mode 2. It fades it out at a round's end and starts it again in the next round
  ([below](#in-the-engine)). It does not play the special theme yet.
- **Stage ambience:** `FUN_00032be0(x, stage)` stops stream 0 at once and starts category 29 entry 0x1F + stage
  (`SE_<STAGE>.adx`) on it, at the BGM option's level. Its only callers are a free battle's intro (`FUN_00042ce0`
  step 5) and its round set-up (`FUN_00043398` step 6); a story battle's set-up goes from step 4 to step 0xC and
  never reaches it ([battle-flow.md](battle-flow.md#the-intro)). It stops with the intro's step 0xB (fade 30
  frames), the set-up's step 9 (fade 60) or step 10 (fade 30), the round's battle theme (fade 30), or any other
  stop of stream 0. The 15 files are mono, 44,100 Hz, 6.9–8.0 s, looping from the start (counted in the files).
  Read from the code, 2026-12-10, and logged live in test 87: a free battle started from フリー対戦モード
  (KYM against HTG in the classroom) called it from the intro (return address 0x42F10, `FUN_00042ce0`) and from
  the round set-up (0x43840, `FUN_00043398`), both times with stage 1, which is entry 0x20, `SE_CLS.adx`. The
  engine does not play it yet.
- **The menus' BGM and a match's end:** `FUN_0009744c(n)` → `FUN_00033c28` maps n to a BGM entry: 0 → 1, 1 → 2,
  2 → 3, 3 → 4, 4 → 5, 5 → 0x1C, 7 → 0x1A, 8 → 0x1B. The main menu and most other pages call it with 0 as they open,
  so they play entry 1, `bgm01_efx`; some sequences call it with 2 (`FUN_0001a848`, `FUN_000c0b1c`), 3
  (`FUN_00013678`, `FUN_00013fd0`, `FUN_00014a9c`, `FUN_0001b318`) or 4 (`FUN_000630bc`, the Shinobu viewer; read
  from the code, 2026-12-10). Test 87 logged entry 1 live at the main menu, also on coming back from a battle, and
  entry 4 on カスタマイズ's first page (sequence 8), with no BGM request at the title (the title movie's sound plays
  there).
  A match's end plays 0x1A after side 0's win and 0x1B after a loss (`FUN_00041534`, n = 7 / 8). A
  movie's sound replaces the BGM: it plays on stream 0 of `DAT_00176540`, the BGM's stream, which stops at once
  (`FUN_0007a784`: `FUN_00032e38(.., 0, 0)`, `FUN_00032d18`; [menus.md](menus.md#story-movies)). All read from the
  code; test 86 logged a lost match's end playing 0x1B live, and the engine's window plays it: test 87's tap of a
  lost match holds `bgm16_efx` at gain 1.0000 (100 % explained), and its main menu `bgm01_efx` (99.9 %).
- **A movie and its sound:** `FUN_0007a784` starts the movie (Sofdec, through the player `DAT_00175328`) paused and
  hidden, and its `.adx` paused (`FUN_00032f80`). The caller waits until Sofdec's status is 2 (`FUN_0007a924`); on
  the next update `FUN_0007a65c` shows the movie and un-pauses both. A system pause (`FUN_0007aa14`) pauses both
  (`FUN_0007a730`). Nothing links them after the start: no `.pmf` holds an audio packet (counted in the 55 files),
  so Sofdec times the picture by its vsync count (`FUN_00116acc`, sync mode 1): it hands out picture n once
  500 · count ≥ 1000 · n − 500, the count rising in `FUN_00118268`, CRI's vsync callback. If that runs once per
  display vsync (59.94 Hz), picture n shows at vsync 2n − 1, 29.97 pictures a second. It does: CRI's "ADX Audio"
  thread (`0xF8C4C`) loops on `sceDisplayWaitVblankStart` and then runs server group 2 (`FUN_0010a488`, the
  table at 0x238864), where Sofdec registers its vsync server (`FUN_00109fc4(2, 0x117070, …)`,
  `mwply_cbfuncSvmVsync`; the decompile has no direct call from 0x117070 to `FUN_00118268`); test 87 counted 59.8
  calls of `FUN_00118268` a second through the title movie, all on that thread, while PPSSPP ran at full speed. The
  `.adx` plays on its own clock. The player's calls: `FUN_000100d0` stops (Sofdec stopped if running, state 3, pause
  flags cleared), `FUN_0001025c` is Sofdec's status 2, `FUN_00010144` is true when no movie runs (no player, or status
  0 or 3). Read from the code, 2026-12-10. The engine starts both together and shows picture n at n · 1001 / 30000 s
  (`engine/src/movie.rs`), half a picture later than the game would at 59.94 Hz.
- **Streams:** `FUN_00010be4(obj, category, binder, index, fade in)` looks the file up in the registry
  (`FUN_00005fec`) and starts it through vtable +0x34 (`FUN_00010a8c`): binder 0 reads `AMFS0000` (`rom.cpk`), 1
  `AMFS0001` (`exrom.cpk`). A fade in of 0 or less starts at full level, otherwise the level rises from 0 over
  that many updates. Every call found passes binder 0; a movie's `.adx` goes to +0x34 directly with binder 1
  (`FUN_00032d18`). Read from the code, 2026-12-10. Seen live with category 29 (BGM), 31 (`S_HTG_O_000`–`002`
  at the title), 35 and 30 (system voices) and 0 (voice list index 4013).
- **Talk-line voices:** `VOICE_START` (0x0F) un-pauses the voice the preload pass queued
  ([scene-opcodes.md](scene-opcodes.md#sound)). The battle's voices are loaded before the match
  (`FUN_00031a94` → `FUN_00033d28`, category 0 through `FUN_0000dec8`) and a scene's voice plays from memory
  (`FUN_000342fc` on stream 2 + role: a loaded one through vtable +0x44, `FUN_00010c50`, else +0x3C,
  `FUN_00010be4`), which is why no `FUN_00010be4` call was seen during battle lines (test 53). `FUN_00033d28`
  leaves voice entries 0xEA5–0xEAE (3749–3758) and 0xF9E–0xFA7 (3998–4007) out of the preload, and
  `FUN_000342fc` streams an index it has not loaded from category 0 at the same index. So both ways play category 0
  entry +0x6E. KYM's lines 43–52 have voices 3749–3758 and TUB's line 43 has 3749 (counted in the line files):
  `HTG`, `MYO`, `KAN`, `NAD` and `BLK_R_SPRO_001.adx`, 44.1 kHz stereo soundtracks to their `.pmf` movies (CMN
  scene 136), streamed. Entries 3998–4007 are `S_KRTK_O_1000`–`1009`; no line file uses them. Read from the code,
  2026-12-10. The engine plays category 0 entry +0x6E, the same file. Nearly all voiced lines use the speaker's own
  folder ([talk-lines.md](talk-lines.md#checked)).

## Levels

How loud each kind of sound plays: read in the code, then measured in the game's output (test 48, 2026-12-04;
the method is in [testing.md](testing.md#headless-testing-no-window-no-sound-no-real-input)).

**The options.** Save data +0x11D0 is the sound-effect volume option, +0x11D4 the BGM's and +0x11D8 the voices'.
New save data sets all three to 100 (`FUN_0002e944` sets save words 0x474–0x476 to 100). The options menu changes them
in steps of 20 (0x14), clamped to 0–100; a change of the BGM option sets stream 0 at once, of the voice option streams 2
and 3 (`FUN_00033068`; read from the code, 2026-12-10).

**Streams.** A stream's start stores option / 100.0 (a float) as its volume (vtable +0x6C); every level change
(vtable +0x74, `FUN_00010e38`) passes volume × fade level to `FUN_000eb398(v, stream)`. That multiplies v by a
master level (the float at module address 0x203368, 1.0) and turns it into ADX's units of 0.1 dB: −999 when
v ≤ 0.0001, else 200 · log10f(v) truncated toward 0. It passes that to `adxt_SetOutVol` (`FUN_000fc86c`). Streams 0
and 1 take the BGM option (BGM, ambience, movies' sound and `B_KYM_370`), 2 and 3 the voice option (talk and system
voices): the code around `FUN_00032d6c` reads +0x11D4 for a stream below 2 and +0x11D8 otherwise, and the start-up
calls `FUN_00033068` with save word 0x475 for stream 0 and 0x476 for streams 2 and 3. A fade moves the fade level
linearly from its start to its end over its frames (`FUN_000112cc`), before the conversion to 0.1 dB.
`FUN_000112cc` runs once per game update, 30 a second, so a 30-frame fade lasts 1.0 s and a 15-frame fade 0.5 s
(test 87: with a breakpoint on it for 8 s each stream's update ran once per scene frame, and leaving a battle from
its pause menu faded two streams, one over 30 steps and one over 15, one step per scene frame).

**Options lowered, live** (test 87). In the test PPSSPP's サウンド options the effect option at 80 and 60 set the effect
channel to 26,214 and 19,660 (`FUN_000e8b08(2, l, r)`, from `FUN_00006cd4`), and the BGM option at 80 and 60 handed −19
and −44 (0.1 dB) to the ADX library's level lookup (`FUN_00101220`, through `FUN_000f8e80`), as the table below reads. ✕
on a slider put the old level back (the effect channel returned to 32,768). Test 101 recorded the output with the effect
option at 80. The tones played at 0.8 of their full level, as the table says (the last row under **Measured** below).

**The ADX library's output** (the CRI ADX PSP renderer; read from the code, 2026-12-10). `FUN_00101220` clamps the
0.1 dB value n to −999…0 and looks up a linear level, lin = trunc(256 · 10^(n / 200)), in the 1000-entry table at
0x18F738 (every entry fits that formula). `FUN_00103d8c` sets each channel's left and right gain to
lin · P[15 + pan] / 255 and lin · P[15 − pan] / 255, rounded half up and clamped to 0–255, from the 31-entry table P
at 0x190750 (255, 254, 253, …, P[15] = 180, …, 13, 0). The mixer (`FUN_00104f54`, `FUN_00106cd0`) adds
(sample · gain) >> 8, and copies the sample at gain 255. A mono stream sits at pan 0, so at 0 dB each side gets
256 · 180 / 255 = 180.7 → 181, a gain of 181 / 256 = 0.7070 (−3.01 dB): the −3 dB of the measurements below. A
stereo stream's channels sit at pans −15 and +15: 255 on their own side (a copy) and 0 on the other. The options
give:

| Option | 0.1 dB | lin | Stereo gain | Mono gain a side | Effect channel volume |
|---|---|---|---|---|---|
| 100 | 0 | 256 | 1.0 | 181 / 256 = 0.707 | 32,768 |
| 80 | −19 | 205 | 205 / 256 = 0.801 | 145 / 256 = 0.566 | 26,214 |
| 60 | −44 | 154 | 0.602 | 109 / 256 = 0.426 | 19,660 |
| 40 | −79 | 103 | 0.402 | 73 / 256 = 0.285 | 13,107 |
| 20 | −139 | 51 | 0.199 | 36 / 256 = 0.141 | 6,553 |
| 0 | −999 | 0 | 0 | 0 | 0 |

**Sound effects.** `FUN_00006cd4(v)`, called with the effect option / 100 (save +0x11D0), sets the effect channel's
volume to (int)(v · 32768) on both sides, linear in the option
(`FUN_000e8b08(2, l, r)`). The effect mixer thread (`FUN_000e8c60`) outputs each mixed buffer on PSP audio
channel 2 at those volumes (`FUN_0013a934(2, l, r, buf)`). `FUN_000e8b24` plays the queued effects through
`FUN_0013bf8c(…, 0x40, handle, &{volume 0x7F, pan 0x40, …})`. sceSasCore gets the tone's word 8 as its left and
right volume (`FUN_0013f400`: pan 64 + 64 − 64 = 64 keeps both, × 0x7F / 127); the factor ½ between that and the
measured word 8 / 8192 is not in the game's code (read from the code, 2026-12-10).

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
| `es_s_snb` tones 0, 2, 3, 6, 9, 10, 11, 14 and 15, each played alone, with the effect option at 80 | word 8 / 8192 × 0.8; tone 6 (1500): 0.146 | −16.7 (tone 6) | 100 % each (test 101) |

So at the default options:

- a stereo ADX stream plays at full level;
- a mono ADX stream plays centred at 1/√2 (−3 dB) on each side: 181 / 256 from the ADX library's pan table (above);
- a tone plays at word 8 / 8192 on each side (2000 / 8192 = 0.2441, 3200 / 8192 = 0.3906), in all 13 banks:
  word 8 = 1000 to 4000 was measured, in `es_s_btl`, `es_s_sys` and every character bank (tests 48–52);
- every sound plays centred. The effect queue's only caller passes pan 0x40, every tone's word 9 is 64, and the
  game never sets a stream's pan: `adxt_SetOutPan` (`FUN_000fcf80`, through `FUN_000fc818`) is only called by
  the ADX library itself (`FUN_000fdb1c`), which re-applies each stream's stored pans. Every fit in the table has
  equal left and right gains (pairs written L / R).

The game's own output clips too: 960 stereo frames in 44 of its 196 seconds. The RMS of its sounding seconds is
−13.5 dBFS; the 99th percentile of |sample| is 21,440.

**Tones that a fit does not find.** Test 52 queued 117 tones by hand, 3 s apart, and its fit found only 72 of them. The
reason is that the tones overlapped: a fit of one tone at a time cannot see a quiet tone under a louder one. Test 101
showed this in two ways:

- It rebuilt test 52's recording from the bank files, with the same order and spacing, and ran the same fit on it. The
  fit found 59 of the 117 with the card choice's tone (`es_s_btl` tone 3) looped under them, and 77 without it. For six
  banks, one of the two gave test 52's own count. KRN's tone 2 landed in the same wrong place as in test 52.
- In the game, nine of SNB's tones, among them those that test 52 had missed, each fit at 100 % when they played alone.

**The unknown sound of test 51.** At 108–115 s of test 51's recording there is a sound that fits no bank. HTG's special
was queued at that point. That recording is gone, so test 101 recorded eight of HTG's specials with every tone logged.
If each logged tone plays whole, the tones explain 60 % of the sound. If tone 13 is cut where the press is missed, they
explain 95 % of the 61 seconds. So there is no sign of a sound that the log misses. That test 51's sound was also a
special cut short is inferred.

## In the engine

With `--out`, a render also writes `audio.wav` (44,100 Hz, stereo, 16-bit) beside the frames
([engine.md](engine.md)). It holds:

- the talk line's voice, from the frame of `VOICE_START`, also when the command turns lip-sync off;
- the `SE_PLAY` tones, from the common bank (`es_s_btl`) or the command side's character bank;
- with `--battle`, side 0's button prompt tones, from `es_s_btl` ([battle-screen.md](battle-screen.md));
- with `--battle`, the battle screen's tones marked "played" in the table above (`hud::Shown`): the bar push, the
  gauges, the round title, a combo's next line and 割込 (tests 53, 55 and 85);
- the tones of the stage parts' animations
  ([stage-format.md](stage-format.md#part-list-stage_stagebin-32-bytes-per-part));
- with `--battle`, the battle's BGM, looped. From the first frame of a round's loser's line it fades out over 30 updates
  (`audio::mix`'s fade times), and it starts again on frame 3 of the next round's start line. Since test 102 round 1's
  BGM also starts on frame 3 of its start line, as in the game.

**Checked** in the engine: in the sound of `--battle 0:0 --seed 4 --out`, the BGM reaches 0 at 30 frames after the
loser's line's start, and stays there until the next round (2026-12-20). In a window's `--sound-tap` it falls to 0
about 1.1 s after the loser's line's start and comes back about 5.3 s after it.

`--window` plays the same sounds on the default sound device (`audio::Output`), each as the window draws its
frame. It fades the BGM at a round's end in the same way (`Output::fade_tagged`, `Voice::fade`).

In `--menu` the window also plays BGM entry 1 on the main menu and the story list, entry 0x1A or 0x1B when a match is
over, and a movie's sound. Each goes on the one BGM stream (`BGM` in `main.rs`). A new track stops the one before it
at once, as in the menus and movies (`FUN_00032b80` / `FUN_0007a784`). The game's 15-frame fade at a special's end
(`FUN_00033fbc`) is not done, as the special theme is not played. A track already playing is not restarted; the game
restarts it (`FUN_00033198` does not check what plays; read from the code, 2026-12-10). Skipping a movie stops only the
BGM stream; the other sounds play on.

In `--menu` the window plays the navigator's voices too, on a stream of their own (`VOICE` in `main.rs`): a new one
stops the one before. Which voice plays where: [menus.md](menus.md#in-the-engine).

`--sound-tap FILE` writes what the device was handed to a WAV (test 46: a whole match without gaps, but clipping in 204
of 402 seconds, with every sound still at full volume; [testing.md](testing.md)). How it sounds to a listener is not
yet tested.

Sounds are placed at 30 frames per second and resampled linearly. Each bank's `.phd` and `.pbd` are read once
and kept; a tone is decoded each time it plays. Shortcuts:

- each sound plays at the level measured in test 48 ([Levels](#levels)): a mono ADX at 1/√2 on each side, a
  stereo ADX at 1.0, a tone at its word 8 / 8192 (`Pcm::gain`, applied in `Voice::next`, so in `--out` and in the
  window). Every sound is centred, as in the game. The tones' other words are not used (each holds the same
  value in every tone, and their ADSR is an at-once attack held at full level), nor the queue's 0x7F on its own (the
  measured tone level holds it). The
  volume options are taken at their default, 100. `--battle 0:0 --seed 1 --out --frames 5960` still clips, less
  than at full volume: 2,687 stereo frames in 58 of 198 seconds (46,808 frames in 110 seconds at full volume), RMS
  −14.4 dBFS (−12.4), 99th percentile of |sample| 19,511 (27,589). With the battle screen's tones (test 53: 125
  sounds, 50 before) 3,602 stereo frames in 74 seconds, RMS −14.1 dBFS, 99th percentile 20,111;
- the battle screen's tones play from the engine's scene events: a gauge's tone when the scene sets it (the game
  plays a landed press's +125 with the hit), a combo line's 0x17 at its start when a next line is queued, as in the
  game (test 55); the hand's tones (the choice's start, the cursor, the card or combo chosen) play in the window
  only, as its keys are pressed (`--out` has no choice); △ plays none, as in the game (no caller of `FUN_00006c4c`
  is on the special's start; test 55); a race plays side 0's right presses but the 12th (0x17) and wrong face buttons
  (0x19), its countdown and won / lost (test 70; the game's 0x17, 0x19, 0x1F and 10 seen live in test 72);
- `VOICE_STOP` and `SE_STOP` do nothing, as no scene uses them;
- a scene's voices and tones play to their end, even when the scene is cut; the game stops them with the scene
  ([above](#how-the-game-plays-sound));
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

- KYM's lines 43–52 and TUB's line 43 streaming `<CHR>_R_SPRO_001.adx` is read from the code, not fitted to a
  recording. Check: fit those files to a `DumpAudio` recording, as test 48 fitted 11 voice files.
- The BGM and voice options below 100 are read from the code ([Levels](#levels)) and the values the game hands on were
  logged (test 87), but only the effect option was measured in the output (at 80, test 101). Check: record a match at
  BGM and voice options 60 and fit the gains.
