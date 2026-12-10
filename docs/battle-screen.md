# The battle screen (HUD)

The battle screen is drawn from sprite files in the [`#AMA` format](sprite-format.md). They are unnamed files of
the `menu` group. A HUD manager plays their animations and sets their frames from the battle's values. The engine
draws the bar, the gauges, the bar-tip icon, the hand, the round title, the matchup banner, the combo counter and the
button prompts (`engine/src/hud.rs`),
and the subtitle and the front card's text with the game's font ([font-format.md](font-format.md), checked in tests
31–33).

Found from the EBOOT (module addresses, base 0x08804000 at run time). Marks: **checked** = compared with a frame
of the running game ([testing.md](testing.md), tests 30–35, 2026-12-04); **read** = read in the decompiled code, not yet
checked in the game.

## Files

`FUN_0006a3a0` loads them into the HUD manager (each `.ama` with the next ID as its `.amt`):

| HUD | File | What it holds |
|---|---|---|
| +0x48 / +0x4C | ID13661–13681, by each side's battle character (setup +8 / +0xC) | name plates |
| +0x50 / +0x54 | `CMN/player_<chr>` of each side | player cards |
| +0x58 | ID13709 | round titles: anim 0 "×" (versus), 1–3 壹/貳/參試合目, 4 開始, 5 letterbox |
| +0x5C | ID13705 | rock-paper-scissors, 先攻, 強制終了 (loaded later, `FUN_000694f8`) |
| +0x60 | ID13713 | the gauges and their labels |
| +0x64 | ID13683–13703, by the player side's character | the bar-tip icon |
| +0x68 | ID13711 | the hand cards, cursor, type icons, matchup banner |
| +0x6C | ID13707 | the bar and the combo counter |
| +0x70 | ID13659 | button prompts (○△✕□ L R), 勝負, 3-2-1 開始, combo and race marks |
| +0x74 | ID13733 | 勝者 / 勝利 |

Name plates by battle character: 0 KYM 13669, 1 HTG 13663, 2 MYO 13673, 3 NAD 13675, 4 TUB 13679, 5 KAN 13665,
6 BLK 13661, 7 MEM 13671, 8 SNB 13677, 10 KRN 13667, 11 TUK 13681. Bar-tip icons: 0 KYM 13691, 1 HTG 13685,
2 MYO 13695, 3 NAD 13697, 4 TUB 13701, 5 KAN 13687, 6 BLK 13683, 7 MEM 13693, 8 SNB 13699, 10 KRN 13689,
11 TUK 13703. The player's side is setup +4 (read).

## The HUD manager (read)

- A 0x80-byte object made by `FUN_000691bc` during the battle setup (`FUN_00032450`), at `*(0x1764B8) + 8`. Its
  vtable (0x1928F0) has the update at +0x24 (`FUN_00069364`) and the draw at +0x2C (`FUN_0006a7d4`). It draws at
  priority 13.
- Once all files are loaded, `FUN_0006a93c` makes the widgets. Each widget has one sprite instance per animation of
  its file (`FUN_0006b488`). A widget shows animations, sets their frames, and plays or loops frame ranges
  (`FUN_0006b8a8` show, `FUN_0006b820` set a frame, `FUN_0006ba64` play s..e−1 once, `FUN_0006bb64` loop s..e−1).
  An animation that is not playing stays on its frame. Positions come from the `.ama` files.
- Draw order, later on top: name plates, gauges, bar, subtitle, cards, bar-tip icon, winner, unused texts, button
  prompts, rock-paper-scissors, round title.

## Bar

The battle's bar (battle +0x44, −1000 to 1000) drives two animations of ID13707 (`FUN_0006f2e4` shows them):

- anim 0: the strip, blue on the left and purple on the right (**checked**);
- anim 1: the fill. Its frame is (bar + 1000) × 200 / 2000, with the bar negated when the player is side 1
  (**checked** at bar 0).

**Moving** (read; checked live, [testing.md](testing.md) test 35; the engine does this, `hud::Shown`). When a card
is played, `FUN_00036830` sets a wait of 30 frames (battle +0x60). When it runs out, `FUN_0003a2bc` takes the push: from the bar's value (+0x4C) by the push (+0x54) over
30 frames (+0x5C). Each frame `FUN_00037114` sets the bar to start + push × ((30 − frames left) × 100 / 30) / 100, in
integers, and hands it to the widget. The widget (`FUN_0006f4e0`, `FUN_0006eef4`) blends from what it shows to that
value, a fifth more each frame, starting again whenever the value changes. So the shown bar starts moving 30 frames
after the card and settles about 34 frames later. When battle +100 is set, the strip shakes by ±2 pixels for 10
frames (read). In a tutorial (setup +0x28 set, `FUN_00036bbc`), `FUN_00037114` holds the moving bar at ±999, so the
bar cannot end a tutorial. The engine plays the tutorial as a normal battle and does not hold it. `FUN_0003a2bc` also
plays the push's tones, and the engine plays them when the bar starts moving (tests 53 and 85;
[audio-format.md](audio-format.md#how-the-game-plays-sound)).

**Bar-tip icon** (the player side's icon file): its anim 0 is an invisible node whose frame is the bar's frame, so
it moves along the bar ((60, 15) at frame 0, (240, 15) at 100, (420, 15) at 200). Anims 1–14 are drawn at that node
(`FUN_0006eccc`; **checked**: the face sits on the bar's middle at bar 0). Its state is set at a push's start
(`FUN_0003a2bc`), for the player's special (`FUN_0003cdc0`, `FUN_0003ceec`, `FUN_0003d088`) and at a round's end
(`FUN_0003b210`), and each state plays these anims (read from the code, 2026-12-09):

| State | When | Anims |
|---|---|---|
| 0 | idle | 1, looping 0–14 |
| 1 | the player's push | 2 looping 0–9, 6 once (held on 8) |
| 8 | the player's combo push | 2 looping, 14 looping 0–24 |
| 10 | the player's cut-in push | 2 looping, 13 looping 0–24 |
| 2 | pushed against, under 300 | 3 looping 0–8, 7 once (held on 10) |
| 3 | pushed against, 300 or more | 3 looping, 7 once, 8 once (held on 15) |
| 7 | the player's special | 2 looping, 12 looping 0–24 |
| 4 / 5 | round won / lost | 4 looping 0–14 and 9 looping 0–29 / 5 looping 0–29 and 10 looping 0–51 |

States 1, 2, 3, 8 and 10 go back to idle when the bar's move ends (`FUN_0006eef4` → `FUN_0006e5c0`); state 7 lasts
until the special ends, and 4 and 5 until the next round starts (`FUN_00043398` case 3 → `FUN_0006e478`). The player's
gauge becoming full (`FUN_0006e754`, `FUN_0006e3a4`) hides anims 6–14 until the next state change and plays anim 11
once over frames 0–20. The engine follows this since 2026-12-09 (`hud::icon_anims`, without the widget's shake offset;
a CPU special's push does not set state 3); not compared with a game frame.

## Gauges

ID13713 (`FUN_00073d4c`, called with each new gauge value): anims 0–2 are the player's ring at the top left,
3–5 the other side's at the top right.

| Gauge | Shown |
|---|---|
| under 500 | ring 1 at frame gauge × 180 / 500 |
| 500–999 | ring 1, and ring 2 at frame (gauge × 180 − 90000) / 500 + 1 (at most 180) |
| 1000 | the full glow, looping frames 20–108 |

**Checked**: gauge 104 shows a small orange arc and 500 a green half ring, as in the game. Ring 1 keeps the frame of
the last value under 500 that the shown value passed. The shown value (widget +0x28) moves at most 10 a frame towards
the gauge (+0x20). Setting a new gauge with its animation plays sound effect 0x14 when it is above the old one and
0x15 when below, once per change (`FUN_00073bb0`; heard live in test 53), and the shown value reaching 1000 plays
0x16 (`FUN_00073fd4`). The attacker's gauge rises when the defender's reply starts (state 6), not with the card.
When no reply follows (a push under 300, test 55), it rises at the card scene's end, as the next turn starts
(test 57). The engine raises it with the next scene, and in `--window` when side 0's turn starts (`Me::turn`),
before side 0 chooses.
The engine follows these rules ([audio-format.md](audio-format.md#how-the-game-plays-sound)).

Labels: anim 10 is the player's, anim 11 the other side's. Frame 0 is 壹 (01), 1 貳 (02), 2 敵 (com) (**checked**:
壹 and 敵 in the tutorial). With a full gauge the player's label is hidden and anim 12, a △ glow, loops frames
0–9. The shown value crossing 250 or 500 upwards plays anim 6 (the player's) or 8 over 17 frames; reaching 1000
plays anim 7 or 9 over 21 frames and sound effect 0x16 (`FUN_00073fd4`). Anims 14 / 15 mark a side whose special is
used up (player +0x28) (read from the code; the engine draws anims 6–9 since 2026-12-09, not 14 / 15).

## Hand cards (ID13711)

The cards are a tall strip at the left of the screen. The 3D view and the subtitle stay visible.

- Anim 0 is the whole hand on one timeline: in 0–4, idle loop 10–19, rotate 31–34 / 41–44, spread view 51–54 then
  loop 65–79, close 20–24, play 120–149, end 241–254 (read). Frames 10–19 match the game's idle hand (**checked**).
- Anim 1 is the cursor frame, anims 6 / 7 the left / right arrows (read).
- The front card's type icon: anim 10 + 6 × type, so 10 石 (type 0), 16 鋏 (1), 22 紙 (2) (**checked**: 石 on the
  tutorial's front card). The spread view uses anims 11–12, 17–18, 23–24 (read).
- Marks on cards: anims 31–33 a combo starter, 34–39 a gauge line (read).
- A time limit of 150 frames, shown by anim 2 at frame 100 − t × 100 / 150; at 0 the front card is played (read).

**Card text**: a text list of 34 entries (read). Entries 0–29 are the player's 30 deck positions, with the card's
line text from the character's text file. Entries 30–33 are "……" for empty slots. Each is written vertically in
the game's font ([font-format.md](font-format.md#vertical-text)), white, size 13 (`FUN_00075444`, read). The column
is centred on a node of ID13711 anim 0, its top 100 pixels above it. The node is found by its segment's id
(`FUN_0006b9a0`, `FUN_0002b9a4`): id 3 for the front card (`FUN_00079134`); ids 0–4 are the anim's five card
nodes. Each text's opacity depends on the hand's mode (widget +0xC); in most modes only the front card's is shown
(read). **Checked** (test 32): the front card's text lands at the game's place, y 55–222, within about a pixel
in x, drawn at 0.65 of the font's pixels (fitted). The engine draws the front card's text while side 0 chooses
(`--battle --window`); the other cards' texts are not drawn.

**Buttons while choosing** (read): ←/→ rotate the hand, L toggles the spread view, ○ plays the front card, □ plays
it as a combo (or a cut-in card), ✕ puts the front card back and draws a new one, ending the turn with no
card, △ starts a special. Up hides or shows the HUD, down the subtitle.

**Matchup banner**: `FUN_00069de4` → `FUN_00075f50`, called when a card is played (read). For the other side's card
(side 1 in a CPU battle) it plays, once each from frame 0 and then holding the last frame:

- the type icon, anim 14 + 6 × type (14 石, 20 鋏, 26 紙), frames 0–48;
- 属性, anim 54, and the type matchup: 55 ○ (wins, ×1.2), 56 ✕ (loses, ×0.8), 57 △ (even), frames 0–54. A
  defender with no card counts as a win;
- 相性, anim 58, and 59 / 60 when the card's percent against the defender's character (line +0x28, +0x2E, … by
  character) is above / below 100, frames 0–54. At exactly 100, anims 58 and 61 are hidden.

The parts fade in over about 10 frames and out by frame 54; the type icon stops at frame 48 of 56, still visible.
When the player's card is played, `FUN_00075f50` only stores the lines. The hand (a state machine on widget +0xC,
`FUN_000749f4`, fed events through `FUN_00074724`) plays the player's own set on the left (read):

- When the player's choice ends (`FUN_00035c94`, event 7), state 0xE (`FUN_000751b8`) plays the hand's close
  (anim 0, frames 241–254) and the type icon 13 + 6 × type over frames 0–9: it flies from the hand.
- State 10 (`FUN_00077b08`) waits for the fly-in to end, then plays the icon on over frames 10–64 and starts 属性
  (anim 46), the matchup (47–49) and 相性 (50) with above / below 100 (51 / 52), frames 0–54, as for the other side.
  At exactly 100, anims 50 and 53 are hidden. So the banner starts 10 frames after the choice. In a combo, the next
  play's card scene sends event 5 (`FUN_0003c5dc`) and state 7 (`FUN_0007689c`) does the same.
- State 0xB (`FUN_00075180`) waits for anim 46 to end.

The type icons are held across scenes (read). Side 0's banner starts 10 frames after the choice ends (`FUN_000751b8`)
and its card's scene starts 4 frames after the choice (a 2-frame sync, `FUN_000c3140`, then `FUN_000319e8`), so on
frame 6 of the card's scene (read from the code, 2026-12-09; one link may make it 5), and the engine starts it there.

In the game it shows, for example, 石 and 紙 with "属性: ✕" and "相性: ○" (**checked**: it appears after a card; its
frames are not yet compared). **Checked** (test 36): side 1's parts sit where the `.ama` file puts them, as in a
game frame. The engine draws the attacker's banner (side 0's or side 1's set) during its card or
combo scene, side 1's from the scene's start and side 0's from its frame 6. When the banners are hidden is not yet
known.

## Other widgets (read)

- **Round title** (`FUN_000710c0`, from `FUN_00043398` at each round's start): in a free battle (setup words 7
  and 8, chapter and other battle, both −1) "×" with both player cards for 30 frames, then 壹/貳/參試合目 for 30
  frames, then 開始 for 30, each over the letterbox (anim 5) and with sound effect 0x1C on its second frame (heard
  live in test 53; the engine plays it). Other battles start at the round's title. These animations are shown, not played (`FUN_00070e94` only counts down), so each stays on its
  frame 0, a full-screen colour card. **Checked** (tests 34 and 85): shot 42 of test 30 is the olive 壹試合目 card with
  the letterbox, and test 85 matched the 貳試合目 card (mean 0.39 levels), as the engine draws them. The engine draws the title, then 開始, over the first 60 frames of each
  round's start line; it does not draw the free battle's "×".
- **Combo counter** (`FUN_0006f438`, `FUN_0006f574`; the engine draws it): at each play of a combo (`FUN_0003ca84`,
  when player +0x330 is set) it shows the count, player +0x434 + 1, then adds one to +0x434. ID13707 anim 4 is 連;
  the ones digit 壹…玖 is anim 15 + digit (16–24), or at exactly 10 a red 拾 (anim 5); from 11, a white 拾 (anim 25)
  goes before it. Each plays frames 0–19 and holds. Small Arabic digits sit below: anim 14 holds the ones (frame
  digit − 1; for 0 the game sets frame 10, past its last key, the 0) and anim 15 the tens. The other side's sit 300
  pixels to the right (`FUN_0006b858`). Anim 2 is a glow around the whole screen, never moved: it fades in over
  frames 0–9 at each combo play's card scene (`FUN_0003c5dc` → `FUN_0006f39c`; `FUN_0006ba64` restarts it at 0
  through `FUN_0002b568`), pulses over 10–19 in a loop (`FUN_0006eef4`), and plays out over 20–29 when the combo
  ends (`FUN_0003cfcc` → `FUN_0006f3f0`, which also hides the count and sets +0x434 to 0). **Checked** (test 37):
  live, 壹連, 貳連 and 參連 show on the starter's and the next lines' scenes, and the engine's pieces match the
  game's to the pixel. The engine shows the count from each combo line's scene start, and does not draw the glow's
  play out.
- **Name plates** (ID13661–13681, HUD widget +0x24: `FUN_0006d9f8`, `FUN_0006db14`): each file has six anims; anims
  0–2 sit at the left edge, 3–5 at the right, both at y 122–138: the character's name in white, for example 阿良々木
  暦. At a round's start, after the title (`FUN_00043398` case 0xE, `FUN_00069790` → `FUN_0006dd3c`), side 0's
  plate plays anim 0 and side 1's anim 3 for 90 frames; then `FUN_0006ddac` swaps them for anims 2 and 5. But
  the plates are never seen: each round's start first hides the widget (case 3, `FUN_000698c0`, through its
  vtable +0x34; a widget draws only while its word +0 is set and +4 is clear, `FUN_0006b40c`), and no code shows
  it again. **Checked** (test 38): in the tutorial the widget runs its 90 frames with +0 = 0 and nothing is drawn.
  The engine does not draw them.
- **Button prompts** (ID13659, HUD widget +0x3C; the engine draws them for side 0). The game starts them only for
  the side the player holds (`FUN_000307c8`: `FUN_00069f1c` when the press's side is the local one). The widget
  runs a mode at +0x10: 1 a combo's sequence (`FUN_00071dc8`), 2 a timed press (`FUN_0007203c`), 3 the counter's
  press (anim 0x32, `FUN_0007226c`), 4 the 12-press race (anims 51–73; `FUN_00072370`, `FUN_0007319c`,
  `FUN_00072418`; its frames in [battle-flow.md](battle-flow.md#specials), test 69). The engine draws the race's
  start (0x33 at once, 0x36 and 0x37 from frame 30, 0x38 from 60, 0x39 from 120), its timer (anim 0x3A) and 12
  prompts (0x3E–0x49) from frame 153, and its result (0x34 for a win, 0x35 with the prompts on frames 50–80 for a
  loss) for 45 frames, on test 69's frames and from the code, not compared with a game frame (test 70). It also draws
  the side markers (`FUN_00072b94`): each side's on its next prompt, at the prompt's (anim 0x3E + n) node 0x124 + n,
  from the race's start, moved with each press and hidden at 12 and at the result; 0x3D for the CPU's side (widget
  +0x28, `FUN_00030a6c`), else 0x3B for side 0 and 0x3C for side 1 (test 71). The game takes a marker's place from
  the node once per press; the engine reads the node at the prompt anim's current frame. Both give the same place:
  the nodes hold still on frames 0–60 of each prompt anim and move only on the loss's frames 61–80, when the markers
  are hidden (read from ID13659, test 72). The race starts when its scene, the counter line, has ended
  (`FUN_00036064`). Anim 49 is 割込, shown for a cut-in (choice 3, `FUN_00071fdc`;
  [battle-flow.md](battle-flow.md), read from the code). 割込's tone 0x1A and anim 49 (frames 0–35) start on the
  cut card's scene frame 46, and the cut-in card's scene starts on its frame 52 (read from the code). **Checked**
  live (test 85): the game called `FUN_00071fdc` and played 0x1A with the cut card's scene counter on 45, which is
  shown frame 46, as the battle reads the counter before the scene steps (test 55). The engine plays both so
  for a cut-in (choice 3) only; for a special interrupt (choice 4) it cuts the card on the same frame without 割込
  (`battle::CUT`, `hud::Shown::cut_at`).
  - *Timed press* (`FUN_0007203c` with the key 0–6, the press's frame and the wide flag; update `FUN_000729bc`). A
    timer counts down from the press's frame. At 39 the button shows (`FUN_00072ea4`: key 0 △ anim 6, 1 ○ 4, 2 ✕ 5,
    3 □ 7, 4 L 8, 5 R 9, 6 L+R 10) with its backing (11 for a face button, 12 for L or R, 13 for L+R). At 22 the
    rings show (`FUN_00072690`: 14 and 15, a ring closing in over 22 frames; the wide window's 21 instead, a red
    ring of 連打, "mash"). The result (`FUN_00072088`): a landed press plays 19 (the wide window's 20, 打) and
    flashes 16 (17 for L or R, 18 for L+R) for 3 frames (`FUN_0007276c`), with sound effect 4 + the press's number
    (5 / 6 / 7 for presses 1–3: the attacker's step, which `FUN_000307c8` keeps at +0x60), 0x17 for the wide window
    on each landing press; a press missed by a key plays sound effect 8. A press not made at all plays none (the
    calls come only from a key). Either result hides the button and backing,
    except in the wide window. In the wide window each further right press after the landing one plays 20 again
    (`FUN_00030efc` state 2). `FUN_000721f0` hides all but 19 and 20 on the frame the press is decided, or for the
    wide window when it closes (test 55), as the engine does.
  - *Sequence* (`FUN_00071dc8` with n = 0–3 and the buttons; `FUN_00072c60` lays it out). Its n + 2 buttons move
    left by 90 / 60 / 30 / 0 pixels for n = 0–3 (anims 22–46). Slots 22 to 23 + n play frames 0–38, icons 30 − n
    to 31 a button's range (△ 50–73, ○ 0–23, ✕ 75–98, □ 25–48), each fading in. Button k is i = 3 − n + k: landed
    (`FUN_00071e50`), its icon 27 + i gives way to 32 + i (a burst) and 37 + i (a small 成功 mark), with sound effect
    0x18; missed, 42 + i shows, with 0x19. 15 frames after the last button or the miss (`FUN_000727ec`), 成功 (47)
    or 失敗 (48) plays frames 0–34 (sound effect 0x2E / 0x2F), the slots play 40–49 and the icons hide; when 47 or
    48 ends, all of it hides. The prompt widget is the battle screen's, not the scene's, so a landed press's hit
    (19 / 20) and its flash, and 成功 / 失敗, play on into the next scene (read from the code); the engine draws them
    so since test 81 (`hud::View::carried`), not compared with a game frame. `FUN_00071dc8` starts the sequence on the previous scene's last frame (test 55); the
    engine starts it with the line's first frame, one update later. Live (test 55), each right button played 0x18,
    a wrong one 0x19, and 成功 / 失敗 0x2E / 0x2F followed.
  - The sound effects are tones of the common bank (bank 1, `es_s_btl`): each of these functions plays them with
    `FUN_00006c4c(DAT_00174fb8, 1, id)` (read from the code). The engine plays them with the prompt
    (`hud::Prompt::sounds`): in `--out`'s `audio.wav` and in `--window` ([testing.md](testing.md), test 42). Live
    (test 53), a landed press 1 and 2 queued 5 and 6, the wide window's landing press 0x17, and a press made 20
    frames early 8, each on the update where the press was decided.

  **Checked** (test 39): live, KYM's timed presses show the button, the closing ring and the wide window's 連打 ring
  as the engine draws them at the same scene frames; the live combo's sequence (test 37's shots) shows its slots,
  bursts and 成功 where the engine draws them. The press frame t is the scene's frame + 1 (test 55); the engine
  keeps each press on the scene's clock ([battle-flow.md](battle-flow.md#specials)).
- **Subtitle**: the played line's text at (240, 268), size 20, white with a black outline (`FUN_00037264`,
  `FUN_0006d880`). (240, 268) is the centre of the line box's bottom edge. Drawn at size / 24 of the font's pixels:
  a scale of 0.83 matches a game frame (**checked**, test 31). It is not typed out. The text keeps its line breaks:
  it splits at every second break into at most 3 pages (`FUN_00022320`; the rest is dropped). Each page but the
  last shows for line +0x0A frames and one more, 12 when +0x0A is 0 or less (`FUN_0006d92c`, `FUN_000214b0`).
  In the line files, 3,555 of the 3,567 texts of one or two rows have +0x0A = −1, and 181 of the 182 longer ones
  60–270. A page's rows are centred and stack upwards from the line box's bottom, 26 pixels apart (fitted, test
  33). The engine draws it in `--battle --out` and `--battle --window` over each scene whose line has text (the
  round-start line and some replies have none).
- **Match end** (`FUN_00035a84`): 壹 / 貳 or 敵 by the winner, with 勝者.

## Not yet known

- The rock-paper-scissors widget's animations. It is loaded only in a free battle (`FUN_000694f8`; setup words 7
  and 8 both −1), and none of the 28 setups in the EBOOT is one.
- Where the card text's scale comes from (it fits 13 / 20; the menus' texts and the subtitle use size / 24,
  [font-format.md](font-format.md#drawing)), the subtitle's row spacing in the code, and which sound each effect
  number is.
- When the banners are hidden.
