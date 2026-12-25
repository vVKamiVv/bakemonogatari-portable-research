# The battle screen (HUD)

The battle screen is drawn from sprite files in the [`#AMA` format](sprite-format.md). They are unnamed files of
the `menu` group. A HUD manager plays their animations and sets their frames from the battle's values. The engine
draws the bar, the gauges, the bar-tip icon, the hand, the round title, the matchup banner, the combo counter and the
button prompts (`engine/src/hud.rs`),
and the subtitle and the front card's text with the game's font ([font-format.md](font-format.md), checked in tests
31, 32 and 92).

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
| +0x74 | ID13733 | the round card: 壹 / 貳 / 敵, 勝利, 勝者, 壹/貳/參試合目 |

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
is played, `FUN_00036830` sets a wait of 30 frames (battle +0x60). When it runs out, `FUN_0003a2bc` takes the push: from
the bar's value (+0x4C) by the push (+0x54) over 30 frames (+0x5C). Each frame `FUN_00037114` sets the bar to start +
push × ((30 − frames left) × 100 / 30) / 100, in integers, and hands it to the widget. The widget (`FUN_0006f4e0`,
`FUN_0006eef4`) blends from what it shows to that value, a fifth more each frame, starting again whenever the value
changes. So the shown bar starts moving 30 frames after the card and settles about 34 frames later.

In a tutorial (setup +0x28 set, `FUN_00036bbc`), `FUN_00037114` holds the moving bar at ±999, so the bar cannot end a
tutorial. The engine plays the tutorial as a normal battle and does not hold it. `FUN_0003a2bc` also plays the push's
tones, and the engine plays them when the bar starts moving (tests 53 and 85;
[audio-format.md](audio-format.md#how-the-game-plays-sound)).

**The shake** (every update logged in test 102; the rule read from the code). A push of 300 or more, for either side,
sets battle +100 (`FUN_0003a2bc`). Each of the move's 30 updates then sets the bar widget's +0x34 to 10 (`FUN_00037114`
→ `FUN_0006f500`), and the widget counts it down. While it is above 0, `FUN_0006eef4` moves the strip, the fill and the
bar-tip icon together, by a new random −2 to 2 pixels on each axis every update. So the shake ends 9 updates after the
move. The engine does the same (`hud::Shown::shaking`), but with its own random numbers, not the game's.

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
once over frames 0–20.

**When the states change** (test 102, every update logged):

- A push's state starts on scene frame 29 and goes back to idle on frame 63 (20 pushes, in states 1, 2, 3, 8 and 10).
  One push could not move the bar, which was already at its end. It kept its state until the round was over.
- State 7 starts on the update before frame 0 of the special's start line. After a missed press it ends on the update
  before frame 0 of line 4, the scene for the miss (`FUN_0003ceec`, battle state 0xB). After a counter's race that the
  player lost, it ends when the race's last line is over (`FUN_0003d088`; read from the code, not logged).
- States 4 and 5 start on the update the battle enters state 20 (all 7 round ends logged: state 5 five times, and state
  4 after both rounds of a match that side 0 won). That is 1 update after state 0xF, so 3 updates after the round's last
  scene is finished ([battle-flow.md](battle-flow.md#the-round)). The bar reaching ±1000 does not start them: in five of
  these round ends the icon first went back to idle, for 29 to 91 updates.
- Frame 0 of the loser's line comes 15 updates after the icon's change in 5 of the 7 round ends logged, and 14 in the
  other two. In the engine it is always 14 (seen in a match that the window's code won on the fixed clock), because the
  line starts 17 updates after the last scene is finished, where the game takes 17 or 18.

**The first frame drawn.** The HUD manager updates the gauges, then the bar-tip icon, then the bar (`FUN_0006ae24`). The
battle sets a push's state before that, so its anims show their frame 1 first. The return to idle comes from the bar's
own update, after the icon's, so idle should show its frame 0 first (read from the code).

The engine follows all of this since test 102 (`hud::icon_anims`, `hud::Shown::coming`, `hud::Shown::turn_over`), with
one difference: a CPU special's push does not set state 3.

**Checked** (test 102): during a push of 300 or more against the player, the icon's face, the drops flying off it, its
flashes and the shake's length match the game on 42 updates in a row. The burning face of a special matches from the
update before its start line, on 28 updates in a row.

## Gauges

ID13713 (`FUN_00073d4c`, called with each new gauge value): anims 0–2 are the player's ring at the top left,
3–5 the other side's at the top right.

| Gauge | Shown |
|---|---|
| under 500 | ring 1 at frame gauge × 180 / 500 |
| 500–999 | ring 1, and ring 2 at frame (gauge × 180 − 90000) / 500 + 1 (at most 180) |
| 1000 | the full glow, looping frames 20–108, with the label, the △ or nothing in the middle (below) |

**Checked**: gauge 104 shows a small orange arc and 500 a green half ring, as in the game. Ring 1 keeps the frame of
the last value under 500 that the shown value passed. The shown value (widget +0x28) moves at most 10 a frame towards
the gauge (+0x20). Setting a new gauge with its animation plays sound effect 0x14 when it is above the old one and
0x15 when below, once per change (`FUN_00073bb0`; heard live in test 53), and the shown value reaching 1000 plays
0x16 (`FUN_00073fd4`). The engine follows these rules ([audio-format.md](audio-format.md#how-the-game-plays-sound)).

The attacker's gauge does not rise with the card. It rises 2 updates after the card's scene is finished, as the
battle enters state 6 (a reply follows) or 0xF (none does; tests 55, 57 and 99). A special's cost leaves the gauge on
the update before its start line's frame 0 (test 99). The engine changes both on the same updates since test 99
(`battle::SETTLE`; [battle-flow.md](battle-flow.md#the-round)).

Labels: anim 10 is the player's, anim 11 the other side's. Frame 0 is 壹 (01), 1 貳 (02), 2 敵 (com) (**checked**: 壹 and 敵
in the tutorial). Each side's label is 敵 when that side is marked a CPU, else 壹 for side 0 and 貳 for side 1
(`FUN_000738f8`). Only side 1 is ever marked, and only in modes 0 (free battle) and 2 (story) (`FUN_0006a93c`,
`FUN_00073b9c`). So in mode 1 (net battle) side 1's label is 貳; a player on side 1 sees 貳 at the left (anim 10) and 壹 at
the right (read from the code, 2026-12-10). The engine has no net battles.

With a full gauge anim 12, a △ glow that loops frames 0–9, takes the label's place while side 0 may choose (below). The
shown value crossing 250 or 500 upwards plays anim 6 (the player's) or 8 over 17 frames; reaching 1000 plays anim 7 or 9
over 21 frames and sound effect 0x16 (`FUN_00073fd4`; read from the code). The engine draws anims 6–9 since 2026-12-09.
**Checked** (test 102, every update logged): at 250 and at 500 the player's anim 6 shows its frame 1 on the update where
the shown value crosses. The engine had started it on frame 0, one update late, and now does the same as the game.

**A gauge that fills.** On the update where the shown value reaches 1000, the player's anim 7 and the bar-tip icon's
anim 11 both show their frame 1. The middle of the ring is then plain white, with no label and no △ (seen in test 102;
until then the engine drew the △ at once). By the code, the arriving value hides the label but does not show the △
(`FUN_00073d4c`). The △ comes when side 0 may next choose, as long as its special is not used up (player +0x28 clear).
That is when its mode (player +0x2C) goes to 2 on its own turn (`FUN_0003c538`), or to 4 as the CPU's card starts
(`FUN_0003c654`).

In the log the △ came 15 updates after the gauge had filled, on the first update of side 0's turn. The loops of the △
and of the glow both count from the update the gauge fills. So the △'s two white frames came 19 and 20 updates after
that update.

The label comes back in three cases, each through `FUN_00073c5c`:

- *Side 0 has chosen.* In test 102 the label came back on the update the battle entered state 2.
- *Side 0's own turn is over* (`FUN_00039b7c` → `FUN_0003c4a8`, as state 0xF ends). This shows only when the gauge fills
  after the choice, for example while the CPU's reply plays. Test 102 captured that once. The ring stayed white through
  the reply, and the label came back on the update state 0 started, 1 update after state 0xF. The △ followed 4 updates
  later, as the CPU's card started.
- *The round is over* (the same two functions, called for the defender too; read from the code). One round of test 102
  ended with side 0's gauge full, but the label was already back, so it does not show this case.

The engine does the same since test 102 (`hud::Middle`). Its white ring, △ and glow match the game's captures on every
update compared (updates 1–27 after the gauge filled). After the CPU's reply and at a round's end it brings the label
back 3 updates after the scene is finished, 1 update after state 0xF, as the game did after the reply
(`hud::Shown::turn_over`). A unit test covers this; the frames were not compared there.

Anims 14 / 15 (🚫) mark a side whose special is used up: anim 14 on the player's side, 15 on the other side
(`FUN_00073cc8`). The mark plays frames 0–5 once and holds frame 5. Its colour key fades it in from frame 0
(clear) to frame 5 (full; read from the file). `FUN_00073cc8` runs when a special starts (`FUN_0003cdc0`) or a
counter line starts (`FUN_0003ceac`, from `FUN_00036a44`). Both functions set player +0x28 and show the mark, but
only while player +0x34 is clear (outside the tutorial). Every round's set-up also runs `FUN_00073cc8` for
both sides (`FUN_00043398` step 0xE → `FUN_00035510`): it shows or hides each mark by +0x28 and plays frames 0–5
again. As +0x28 lasts the battle, a used mark shows in every later round (read from the code).

Test 97 saw the marks live, with the tutorial flags cleared. KYM's mark faded in over the 壹 label in 4 updates,
starting on the update that set +0x28, and was full on the fifth. A mark that already shows plays again from
frame 0. TUB's mark, on from an earlier counter, went back to its first frame and faded in again at a later
counter and at TUB's special after a lost race, each time on the update before the line's frame 0. TUB could
counter again only because the test's logger had cleared its +0x28; its special after the race started with +0x28
still set. Both sides' marks stayed on through the later turns of round 1. Test 97 did not reach round 2.

Test 98 saw a used mark play again at round 2's start, with every update logged and the tutorial flags clear
through the round's set-up. KYM's mark had shown since its counter in round 1. It went with the HUD at the round's
end and stayed off through the title. One update of flat colour followed 開始's last update, and then round 2's
start line (TUB's line 8) showed its frame 0. The HUD came back on the line's frame 2, and the mark with it.
Measured by how red the label's corner was on each update, the mark's frame 1 showed on the line's frame 2 and its
frame 5 (full) on frame 6: the same fade as at KYM's counter in that run.

Test 99 measured TUB's mark (anim 15) the same way, at the start of her special. Over 5 updates it was at about 0.20,
0.39, 0.59, 0.78 and 0.99 of its full red, starting on the update before her start line's frame 0. Those are the
anim's frames 1–5, so frame 0 is never drawn, and the mark is full on the line's frame 3.

The engine draws the marks since test 97 (`hud::Fx::used`, `hud::Shown::mark`). A side's mark starts at its special's
start line or its counter line (system lines 33–38, `battle::marks_used`), also when it already shows. Since test 99
it does so on the same update as the game: its frame 1 shows on the update before the line's frame 0, and it is full
on the line's frame 3. A new round plays a shown mark again (`hud::Shown::set`). It comes back with the rest of the
battle screen on the start line's frame 2 and shows its frame 1 there, as in test 98.

## Hand cards (ID13711)

The cards are a tall strip at the left of the screen. The 3D view and the subtitle stay visible.

- Anim 0 is the whole hand on one timeline: in 0–4, idle loop 10–19, rotate 31–34 / 41–44, spread view 51–54 then
  loop 65–79, close 20–24, play 120–149, end 241–254 (read). The hand starts the play and the end with
  `FUN_0006ba64`, which plays a range once from its start frame to its end frame − 1, then holds the end frame
  (read from the code). Frames 10–19 match the game's idle hand (**checked**). The play (120–149) is called the
  decide below: the hand's animation after side 0 picks a card. The end (241–254) is called the close below: it
  follows the decide (test 94). Frames 20–24 play instead of the decide in one case (below).
- Anim 1 is the cursor frame. Anims 6 and 7 are the left and right arrows, 16 by 16 pixels, 20 pixels to each side
  of their anchor and 107 above it (drawn from ID13711). Anim 2 is the time bar (below). `FUN_0007597c` places all
  three on anim 1's node 6 when the hand opens and after each turn. It holds the arrows on frame 0 and starts the
  bar on frame 0, where the bar is clear (read from the code). On the hand's turn (← / →, below), the arrow on
  that side plays frames 10–15, which move it 4 pixels out and back (drawn from ID13711). The turn's end calls
  `FUN_0007597c` again after 4 updates, so frames 10–13 show (read from the code). In test 95's game captures the
  arrows lie over the bar, within a pixel of where the engine draws them.
- The front card's type icon: anim 10 + 6 × type, so 10 石 (type 0), 16 鋏 (1), 22 紙 (2) (**checked**: 石 on the
  tutorial's front card). The spread view uses anims 11–12, 17–18, 23–24 (read).
- Marks beside the front card (read from the code; the engine draws them since test 102). A card that can start a combo
  shows anim 31 (連撃), one that can cut in anim 34 (割り込み), and one that can do both anim 40. The mark comes in with
  the front card's icon over frames 0–10, loops 10–18 and leaves over 21–24. While the front card has a mark, the □ sign
  (anim 5, frame 0) sits on anim 1's node 6 (`FUN_00075c38`). The battle sends the two flags for each card
  (`FUN_0003c654` and `FUN_0003f5e8` → `FUN_00074810`). A card counts as a starter when `FUN_0004b2ac` says so and its
  next line exists (`FUN_00040494`), and as a cut-in when `FUN_0004b3b0` says so. The spread view has marks of its own
  among anims 31–39 (read); the engine has no spread view.
- A time limit of 150 updates for side 0's choice (read from the code). The hand's count, +0x54, starts at 150. While
  its run flag, +0x50, is set, `FUN_000745ec` lowers the count by 1 each update. When side 0's turn starts
  (`FUN_0003c538`), `FUN_0007484c` sets +0x50 and starts tone 3. A pick (event 4) and the hand's reset (`FUN_000743bc`)
  set +0x54 back to 150. Anim 2, the time bar, shows frame 100 − left × 100 / 150, where left is +0x54, with integer
  division (`FUN_00075b00`). From frame 0 to 100 the bar grows up the card's frame, from nothing to 207 pixels (drawn
  from ID13711). In test 95's game captures it is green early in the count, then orange, and red near the end. At 0,
  `FUN_000748b8` reports the time-out, and the battle posts the front card's slot event, as ○ does (`FUN_0003f0b8`). On
  an empty front slot, the time-out plays a turn with no card (seen live in test 96,
  [battle-flow.md](battle-flow.md#scene-slots)). The engine's window does the same (from its code; the window was not
  run in test 96). **Checked** (test 95, every update logged): while the CPU's card played with side 0's hand open (the
  defender's mode 4, [battle-flow.md](battle-flow.md#drawing-and-the-cpus-choice)), +0x50 was 0 and +0x54 stayed 150. At
  the first logged update with the battle in state 1 (the attacker chooses, [battle-flow.md](battle-flow.md#the-round))
  and side 0 attacking, +0x50 was 1 and +0x54 was 149. +0x54 then fell by 1 each update, down to 74 at the last update
  logged. In another run with no key pressed, the hand went to the decide (state 5) 152 updates after the battle entered
  state 1 with side 0 attacking. Test 102 logged the count down to 5. The engine's window was then run on a fixed clock,
  with the same two keys pressed at the same counts. On 112 updates in a row its bar had the game's height, within one
  pixel row, and the same change from green to orange.

**Card text**: a text list of 34 entries (read). Entries 0–29 are the player's 30 deck positions, with the card's line
text from the character's text file. Entries 30–33 are "……" for empty slots. Each is written vertically in the game's
font ([font-format.md](font-format.md#vertical-text)), white, size 13 (`FUN_00075444`, read). The column is centred on a
node of ID13711 anim 0, its top 100 pixels above it. The node is found by its segment's id (`FUN_0006b9a0`,
`FUN_0002b9a4`); ids 0–4 are the anim's five card nodes, and "node N" below is the node with id N. `FUN_00079134` picks
the id: 3 for the front card, but 1 in the hand's states 5 and 0xE (the decide and the update after it; read from the
code). On anim 0's frames 120–150, node 3 moves to x 148 and is hidden, and node 1 is the card shown, at (28, 154),
where the idle hand's node 3 stands (drawn from ID13711). So the chosen card's text stays in place through the decide,
as test 94's frames show. Each text's opacity depends on the hand's state (widget +0xC; `FUN_00075444`, read). In states
4, 5, 6, 0xA and 0xE only the front card's text shows, at full opacity. In 0xD (the spread view) all three show. In 1
and 2 (a turn) two texts cross-fade (below). In the other states, 0xC included, the text of the card in +0x3C shows at
twice its node's alpha. **Checked** (test 32): the front card's text lands at the game's place, y 55–222, within about a
pixel in x, drawn at 0.65 of the font's pixels: 13 / 20, the vertical text's scale
([font-format.md](font-format.md#drawing); read from the code, 2026-12-10). The text has no black outline, unlike the
subtitle (test 102). The engine draws the front card's text while side 0 chooses (`--battle --window`), and the played
card's text through the decide and the close (`--out` and the window, test 94). During the hand's turn (below) it also
draws the old front card's text as it fades out (test 95); the other cards' texts are not drawn. Live in a free battle
(test 92), the 15-character card その手の期待はするだけ無駄だぞ showed its first 13 characters and "…", matching `hud::card_column`.
The card どうもしない　続けて kept its full-width space as a gap (the font file has U+3000, glyph 107; read from the character map
in test 92), matching how the engine sets it.

**The turn** (← / → while side 0 chooses; read from the code, logged once per update in test 95). In state 0xC, → is
event 1 and ← event 2 (`FUN_00078278`). The front slot (+0x38) moves one up (→) or down (←), wrapping. Empty slots are
not skipped (seen live in test 102). Anim 0 plays frames 31–35 (→) or 41–45 (←) once (`FUN_0006ba64`), so 31–34 or 41–44
show. The arrow on that side plays its frames 10–15. The old front card's type icon plays its fade-out, frames 20–25
(`FUN_00079728`); drawn from ID13711, it is at half opacity on frame 21 and gone from frame 22. The hand then goes to
state 2 (→) or 1 (←). +0x48 starts at 0, and `FUN_0007577c` adds 32 to it each update before the texts are drawn, up to
255. In states 1 and 2 the new front card's text has opacity +0x48 / 255, the old front card's (the slot in +0x3C) (255
− +0x48) / 255, and the other texts are hidden (`FUN_00075444`). The new text sits on node 2 (→) or node 4 (←), and the
old one on node 3 (`FUN_00079134`). Over anim 0's frames 31–35 every node moves one place, 6 pixels up and to the right;
over 41–45, 6 pixels down and to the left. So the new card slides into the front place (node positions drawn from
ID13711). Once anim 0 stops, after 4 updates, `FUN_00074d9c` (state 2) or `FUN_00074c54` (state 1) sets +0x3C to the new
front slot, starts the new front card's icon (frames 0–5, `FUN_00079554`) and returns to state 0xC, where only the front
card's text shows. It also restarts anim 0's idle loop on frame 10 (`FUN_0006bb64`) and resets the arrows and the bar's
place (`FUN_0007597c`).

The front slot stays the same from one of side 0's turns to the next, even when its card has been played and no new one
came. Each round's set-up puts it back to 0 (`FUN_0006946c` → `FUN_000743bc`; seen live in test 102). The engine's
window does the same.

**Keys during the turn** (read from the code): ← and → are dropped (`FUN_000749b0`). ✕, ○, □ and the time-out
are read only in states 0xC and 0xD: `FUN_0003f0b8` returns at once in any other state (`FUN_000748e0`). It tests
bits 0x4000 (✕), 0x2000 (○) and 0x8000 (□) of `DAT_0023f09c`, which holds only the presses new in this update
([menus.md](menus.md)). So one of these buttons pressed during the turn is lost, and the time-out waits for the
turn's end. △ (bit 0x1000) is read by `FUN_0003dac4`. `FUN_0003c2c8` calls it before `FUN_0003f0b8`, in the
player's modes 2 (choosing a card) and 4 (defending; [battle-flow.md](battle-flow.md#the-player-object)). Besides
the button, `FUN_0003dac4` checks only that the player is human (+0x04 = 0), its gauge is full and its +0x28 is
clear (`FUN_0003d564`; +0x28 is set once the side has started a special or countered). It does not check the
hand's state, so △ starts a special during a turn too.

In test 95's log, state 2 came 2 updates after → was sent (the pad's 2-update delay, test 89), with +0x38 one up
and +0x48 at 32. Over the next updates +0x48 was 64, 96 and 128, and on the fifth update the state was 0xC with
+0x3C equal to +0x38. ← gave the same with state 1. In test 95's game captures the two texts overlap in one
column as one fades into the other, and the type icon changes the same way. Test 92's "within about 0.15 s" fits
the 4 updates. The engine plays the turn in the window, as read from the code (`hud::items`, unit test
`hand_turn`). **Checked** (test 102): with the window on a fixed clock, the turn matches the game update by update,
the fading texts included.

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

- A pick sends the hand event 4. State 0xC (`FUN_00078278`) then starts the decide and moves to state 5
  (`FUN_000750b8`; timed in the table below). State 5 keeps events 7 (the choice's end, `FUN_00035c94`) and 8 in
  the hand's event queue, drops any other event, and moves to state 0xE once anim 0 ends.
- State 0xE (`FUN_000751b8`) takes event 7. It plays the hand's close (anim 0 from 0xF1 to 0xFF: frames 241–254,
  then 255 held) and the type icon 13 + 6 × type over frames 0–10, which flies the icon from the hand. It then moves
  to state 10. If the hand's chosen slot (widget +0x40) is 3, it moves to state 0x10 instead, with no close and no
  fly-in (read from the code, 2026-12-17). The battle's choice code (`FUN_0003f5e8`) sets +0x40 through
  `FUN_00069c34` → `FUN_0007482c`: to 0, 1 or 2 when `FUN_000c2f94` reports 0x13, 0x14 or 0x15, else to 3. The
  hand's resets also set it to 3 (read from the code).
- State 10 (`FUN_00077b08`) waits for the fly-in to end, then plays the icon on over frames 10–64 and starts 属性
  (anim 46), the matchup (47–49) and 相性 (50) with above / below 100 (51 / 52), frames 0–54, as for the other side.
  At exactly 100, anims 50 and 53 are hidden. In a combo, the next play's card scene sends event 5
  (`FUN_0003c5dc`) and state 7 (`FUN_0007689c`) does the same.
- State 0xB (`FUN_00075180`) waits for anim 46 to end.

**Side 0's banner, live** (test 91). In a free battle (KYM against HTG on 教室), the screen was captured about 5
times a second. Each capture was tagged with the card scene player's frame counter (`player +0x10`), read just
before and after the capture. Over 8 of side 0's card plays, the front card's type icon and text stayed at the
hand's place until near frame 27 of the card's scene. The icon then flew to the centre over frames 0–9 of anim
13 + 6 × type. In ID13711, frame 0 sits at the hand's place (47, 47) and frame 10 at (212, 47) (drawn from the
file); the captures show the icon at both places. 属性 faded in from near frame 37, varying by about 3 frames
between plays, and was fully shown by frames 44–53. Test 90's tutorial captures of KYM line 151 agree (checked in
test 91): the icon is mid-flight on frame 36, and 属性 is shown by frame 55. Test 94 logged every update and timed
these steps exactly: the fly-in starts on scene frame 27 and 属性 on 37 (below).

**What waits before the fly-in** (test 94). The tutorial was played as a normal battle. A pausing breakpoint on the
sequence manager's per-update call (`FUN_000119a4`, at 0x119A8, as in test 93) stopped the game once per update.
At each stop the hand's state (widget +0xC), the card scene's frame counter (scene object +0x10) and both VRAM
buffers were logged. Over 6 of side 0's card plays in two test runs, the card scene's frame went up by exactly 1 per
update, and the hand's states came on the same scene frames each time. In one play, a CPU's special cut in after
the card scene's frame 49 ([open-checks.md](open-checks.md#battle-rules)); state 0x10 still came 55 updates after
state 0xB.

| Scene frame | Hand state | What happens |
|---|---|---|
| from 4 updates before frame 0 | 5 (`FUN_000750b8`) | the decide, started by event 4 in state 0xC (`FUN_00078278`): anim 0 from frame 120 to 150 (30 frames), and the 決 emblem (anim 62) placed on the chosen card's node (`FUN_00079134`, `FUN_0006b858`) |
| 26 | 0xE (`FUN_000751b8`) | anim 0 has ended, so state 5 has moved on |
| 27 | 10 (`FUN_00077b08`) | state 0xE has taken event 7 and started the hand's close (anim 0 frames 241–254, then 255 held) and the icon's fly-in |
| 37 | 0xB (`FUN_00075180`) | the fly-in is over: the icon plays on and 属性 (anim 46) starts |
| 92 | 0x10 (`FUN_0007652c`) | anim 46 has ended |

So the wait before the fly-in is the decide. It runs 30 frames from the pick, and the card's scene starts 4 frames into
it (read from the code and logged at every update). When the chosen slot (+0x40) is 3, no slot is chosen. Event 4 then
plays a short form of the decide: anim 0 frames 20–24, and it holds 25 (read from the code).

**Which choices set the chosen slot** (read from the code, test 101). `FUN_00074138`, `FUN_000743bc` and `FUN_0007652c`
set +0x40 to 3. Only `FUN_0007482c` sets it to a slot; the battle's choice code (`FUN_0003f5e8`) calls it through
`FUN_00069c34`. The hand's state 5 is the decide, so its length shows which form played:

| Choice | Chosen slot (+0x40) | Updates in state 5 |
|---|---|---|
| ○ or the time-out on a card, □ for a cut-in or a combo | the slot | 30 |
| ✕ (the front card goes back and a new one is dealt; the turn is played with no card) | 3 | 5 |
| ○, □ or the time-out on an empty slot | 3 | 5 |
| △ for a special or a counter | 3 | 5 |
| the round's end closing the hand | 3 | 5 |

**Checked** live in test 101, with every update logged. ○ on a card (once) set the slot, and state 5 lasted 30 updates.
✕ (four times) left +0x40 at 3, and state 5 lasted 5 updates; then came states 0xE and 0x10. Test 96 logged the same
states for the time-out on an empty slot. Test 102 logged △ for a special, the round's end (from the update the battle
enters state 20) and ○ on an empty slot. Each left +0x40 at 3, with 5 updates in state 5. □ on an empty slot (twice) did
the same, with state 5 starting 4 updates after the press. △ for a counter was not logged.

Until scene frame 27 the game shows the chosen card, its text and its type icon at the hand's place, with the 決
emblem over the card's middle (test 94's captures). The emblem is fully shown from about scene frame 0 to 12, very
faint on 16 and gone from 17. This fits anim 62 starting with the decide, so that its frame is the scene frame + 4:
in ID13711 its alpha is 1.0 over frames 8–16, 0.2 on 20 and 0 from 21 (drawn from the file). Over scene frames
27–31 the card slides out to the left.

An earlier reading of the code (2026-12-09) put the banner's start on scene frame 6. It had the card's scene start
4 frames after the choice, through a 2-frame sync in `FUN_000c3140` and then `FUN_000319e8`. The 4 frames agree
with the log, but that reading missed the decide, which plays before state 0xE (`FUN_000751b8`).

**In the engine** (`hud::items` in `engine/src/hud.rs`). During side 0's card scene, up to scene frame 26, the engine
draws the decide: anim 0 at frame 124 + scene frame (capped at 150), the card's type icon (anim 10 + 6 × type) and its
text. It draws the 決 emblem as anim 62 at frame scene frame + 4, up to anim frame 20 (scene frame 16). From scene frame
27 it draws the close, anim 0 frames 241–253, as the icon flies in; 属性 and 相性 start on frame 37. From scene frame 40 it
draws no hand (a shortcut): the game holds the close's end frame, 255, but by frame 254 the cards are off screen at
alpha 0.04 (drawn from ID13711). The engine places the text and the emblem on node 1 during the decide, where the game's
frames show them, and the text on node 3 during the close (see **Card text** above). It draws the decide for side 0's
plain card and for a combo's starter, from 4 updates before the scene's frame 0 (`hud::lead_in`). Since test 102 the
window also plays the decide's short form, for △ and for a turn with no card (`hud::Hand::short`, `hud::SHORT`). For △,
the frames drawn match the game on 7 updates in a row. ✕ is not in the engine.

**The hand while the CPU's card plays, and a cut-in** (test 102, every update logged). While the CPU's card plays, the
game shows side 0's hand, open so that side 0 can cut in. □ on a cut-in card started the decide's long form 6 updates
before the cut-in card's frame 0, where a plain card's starts 4 before. The 2 extra updates are battle states 0xF and 0,
which end the CPU's turn first. The decide lasts 30 updates as usual, so it ends 2 scene frames earlier than a plain
card's, and all that follows comes 2 frames earlier too:

| Scene frame of the cut-in card | Hand state | What happens |
|---|---|---|
| 0–23 | 5 | the decide |
| 24 | 0xE | anim 0 has ended |
| 25 | 10 | the icon's fly-in starts |
| 35 | 0xB | 属性 starts |
| 90 | 0x10 | 属性 has ended |

On a plain card the fly-in starts on frame 27, and 属性 starts on 37 and has ended on 92. The engine has none of this and
shows no hand during the CPU's card, because its side 0 cannot interrupt.

**Checked** (test 94). In a `--battle 0:0 --seed 1 --out` render, frames 0–31 of KYM line 151 matched the game's
per-update captures in the card's place, its icon, the emblem's fade and the close. The card's text was not
compared. Test 94 had overwritten all 30 entries of side 0's deck (player +0x3C) with one card, and the game's
card kept the text of the card dealt before it (いや、違う違う違う！自分…) while line 151 played. The engine draws
the played line's text, which is what a card's text holds (entries 0–29 above). In the window
(`--battle 0:0 --seed 1 --window`, captures about 0.05 s apart), one pick showed the decide with the played card's
text (ひねてなんかない, KYM line 56) and the emblem, then the close. In test 102 the window's frames were the same as `--out`'s
through the whole card, except for the bar-tip icon, which was at another point of its loop.

In the game the banner shows, for example, 鋏 and 石 with "属性: ✕" (test 90's tutorial capture of KYM line 151,
frame 55). **Checked** (test 36): side 1's parts sit where the `.ama` file puts them, as in a game frame. Side 1's
banner reads "○:属性" right of centre, under its icon at (268, 47) (drawn from ID13711; test 91's captures show it
there). The engine draws the attacker's banner, side 0's or side 1's set: side 1's, and that of a combo's next line,
from the update before the scene's frame 0, and side 0's as above (`hud::lead_in`, `hud::items`).

**Side 0's banner past its own scene** (test 99, run c1). Side 0's icon and 属性 row are not cut when side 1's next
scene starts. After a short scene of side 0's they played on to their own last frame, over side 1's scene (the run's
updates 47–53). The engine does the same (`hud::Fx::card`).

**Side 0's hand and banner through a combo** (test 99, run d1, every update logged). A three-line combo (KYM lines
150, 151 and 152) was started with □ and all its button sequences landed. The hand's states came on these scene
frames:

| Line | Hand state | Scene frame |
|---|---|---|
| the starter | 5 (the decide) | from 4 updates before frame 0, as for a plain card |
| the starter | 0xE | 26 |
| the starter | 10 | 27 |
| the starter | 7 (`FUN_0007689c`) | 28 |
| the starter | 0xF (`FUN_00078958`) | 33 |
| the middle line | 8 (`FUN_00076e34`) | the update before frame 0 |
| the middle line | 7 | 4 |
| the middle line | 0xF | 9 |
| the last line | 8 | the update before frame 0 |
| the last line | 9 (`FUN_0007759c`) | 4 |
| the last line | 0x10 | 10 |

- *The next card*: ID13711's anim 9 is a card that slides into the front place, drawn while the combo runs. It
  enters over frames 0–5 from the state 7 update, then loops 5–20. When the next line starts, the same card leaves
  on frames 21–24, over the scene frames 0–3. It carries the next line's text, placed on its node 0x21
  (`FUN_0007569c`, read from the code), and that line's type icon (anim 15 + 6 × type). The combo's last line brings
  no new card.
- *The banner*: on the middle and the last line everything runs 28 frames earlier than on a plain card. The icon flies
  in from the update before frame 0, and 属性 starts on frame 9. The icon and the 属性 row fade on frames 60–63 and are
  gone on 64.
- *The count and the glow*: 壹連, 貳連, 參連 and the glow around the screen (ID13707) first show on the update before
  the line's frame 0. So they are on their frame 2 at the scene's frame 0.
- *The end*: the combo is over as its last scene is finished, on the update that enters state 6 or 0xF
  (`FUN_0003cfcc`, read from the code). The count goes at once and the glow plays out ([below](#other-widgets-read)).
- *The starter's banner*: its icon never faded, and its 属性 row started near frame 28. The test itself caused this (read
  from the code, test 101). It had rewritten side 0's deck but not the cards already dealt, so the icon in the hand (鋏)
  did not match the type of the line that played (石). State 0xE flies in the icon of the hand's slot (`FUN_000751b8`).
  The combo's states (7, 8, 9 and 0xF) wait for the icon of the line's own type instead, and play that one on. For a
  starter that the game dealt, the two icons are the same, and its banner runs as a plain card's does. Test 102 saw this
  live: the icon played on and the row started on frame 37, while the hand went to state 7 on frame 28 and 0xF on 33, as
  above.

**A missed combo sequence** (test 99, run e1). The first sequence's first button was wrong. The next card still came in
on scene frame 28 and stayed to the scene's end. The hand went to state 8 as the battle entered state 0xF, then to 9,
0x10, 0 and 0xC over the next 13 updates, and the card left over the first 5 of them. The count went with state 0xF. The
glow lasted 9 updates more. Side 0's 属性 row then played once more, over TUB's card.

The game's own code repeats that row; the rewritten deck is not the cause (read from the code, test 101). When no next
line comes, state 8 clears the mark "banner played" (widget +0x70, `FUN_00076e34`). State 9 plays the current line's
banner whenever the mark is clear (`FUN_0007759c`). After a landed combo, that is the last line's banner. After a missed
sequence it is the missed line's banner, which then plays a second time. **Checked** (test 102): with a card that the
game dealt, the type icon plays again too. It starts from its frame 10 as the row starts again from its frame 0.

Since test 99 the engine draws the next card with its icon and text, a next line's banner 28 frames earlier, the count
and the glow from the update before the scene, the glow's play-out, and the waiting card's exit after a missed sequence
(`hud::lead_in`, `hud::Shown::end_combo`). It gives the starter a plain card's banner. Since test 102 it also plays the
row and the icon again after a missed sequence.

**When the banners and type icons hide** (read from the code, 2026-12-10). A part played once stops on its last
frame and stays shown. The 属性 and 相性 parts are clear on their last frame by their own fade, and side 0's type
icon fades out on its last frames (drawn from ID13711, test 91), but side 1's type icon stays visible.
Every call that hides them:

| Call | When | What it hides |
|---|---|---|
| `FUN_000743bc` (from `FUN_0006946c`) | each round's start (`FUN_00043398` case 3) | hand anims 5–7, 10–27 (all type icons), 31–45, 46–61 (both banners), 62 |
| `FUN_000698c0` | each round's start (case 3), the match's end (`FUN_00041534`), `FUN_00035068` | the whole hand widget (its draw flag, through its vtable +0x34, `FUN_00074708`), so both banners; also the name plates, bar, bar-tip icon, gauges and prompts. The hand's own states turn it on again at its next event (`FUN_0007652c` and others) |
| `FUN_000751b8` (state 0xE) | side 0's choice ends with a card | anims 10–27 except 14 / 20 / 26: side 0's last icon and the front card's icons; side 1's icon stays |
| `FUN_00075f50` | side 1's next card, or side 1 with no card | 14 / 20 / 26 (side 1's last icon), before the new one starts; at exactly 100, 58 and 61 |
| states 7–10 and 0xF (`FUN_0007689c` … `FUN_00078958`) | side 0's banner | at exactly 100, 50 and 53; state 0xF on event 6 hides 13 / 19 / 25 before starting the next icon |

So side 1's icon stays on its frame 48, which is fully opaque in ID13711 (drawn from the file), until side 1's next
card or the round's start (read from the code). Side 0's icon fades on its
last frames, from alpha 0.8 on frame 61 to 0.2 on frame 64, its last (drawn from ID13711, test 91). **Checked** live
(test 91): side 1's last icon stays visible beside side 0's icon through side 0's next card scene and the choice after
it. With every update logged (test 94), side 0's icon and its 属性 row were fully shown to scene frame 87. They faded over
88–91, were very faint on 90 and 91, and were gone on 92. Those are the icon's anim frames 61–64, at one anim frame per
scene frame from the fly-in's start on frame 27. Test 99 measured the same frames again, in test 94's captures: both
parts are hidden on the update after their last frame. Side 1's icon and row start on the update before the scene, so
they are on frame 2 at its frame 0. The icon's white flash falls on scene frame 5, the row fades over 49–52 and is gone
on 53, and the icon stays. The engine's render of the same line fades the icon on the same frames. In the icon's box,
the difference from the background on frames 88–91 is about 0.8, 0.6, 0.4 and 0.2 of the fully shown icon's, in both the
game's captures and the engine's frames (measured in test 94). Test 91 had seen the icon "gone by frame 90" in captures
about 6 frames apart; it likely counted the faint frames as gone (not re-checked). The HUD switch (↑, save +0x11E0;
`FUN_0003b590` → `FUN_0006a104`) sets the hidden flag of the name plates, gauges, bar-tip icon, and bar only, not of the
hand, so it leaves the banners shown (read from the code). The engine keeps side 1's last type icon on frame 48 in every
later scene until side 1's next card or the round's start (`hud::Fx::held`, test 91). It also hides that icon on a turn
where side 1 plays no card, as `FUN_00075f50` does (`hud::Shown::no_card`). **Checked** live (test 96, run h1, every
update logged): side 1's held type icon (紙) stayed shown through side 0's card and the start of side 1's next turn. With
side 1's hand emptied, the icon was gone from the update the battle entered state 3, one update before the turn's scene
showed its frame 0, and it stayed gone through side 0's next card. The engine hides it with the scene's first frame. The
turn showed no banner, only the subtitle "……".

## Other widgets (read)

- **Round title** (`FUN_000710c0`, from `FUN_00043398` at each round's start): in a free battle (setup words 7
  and 8, chapter and other battle, both −1) "×" with both player cards for 30 frames, then 壹/貳/參試合目 for 30
  frames, then 開始 for 30, each over the letterbox (anim 5) and with sound effect 0x1C on its second frame (heard
  live in test 53; the engine plays it). Other battles start at the round's title. These animations are shown, not
  played (`FUN_00070e94` only counts down), so each stays on its frame 0, a full-screen colour card. **Checked**
  (tests 34 and 85): shot 42 of test 30 is the olive 壹試合目 card with the letterbox, and test 85 matched the 貳試合目
  card (mean 0.39 levels), as the engine draws them.

  **Checked** live (tests 96, 98, 99 and 102, every update logged). Each round starts the same way, round 1 included:

  | Updates | What shows |
  |---|---|
  | 2 | one flat colour, RGB (90, 35, 0) in 教室. Before round 1 it is white instead, for at least 1 update |
  | 29 | the round's title (貳試合目 in tests 98 and 99, 參試合目 in test 96) |
  | 31 | 開始 |
  | 1 | the flat colour again |
  | then | the start line, from its frame 0; the battle screen comes back on the line's frame 2 ([Gauges](#gauges)) |

  The flat colour is the stage's clear colour, which the stage keeps at +0x59B8
  ([stage-format.md](stage-format.md#scene-presets-stage_stage_scenebin-44-bytes-each)). A round's end empties the
  scene slots (`FUN_000354d8`), so the screen is cleared and nothing is drawn on it (read from the code). The CPU's
  first card cuts the start line after its frame 52 ([battle-flow.md](battle-flow.md#the-round)).

  The engine follows this (`hud::BEGIN`, `hud::TITLE`, `hud::flat`), since test 102 for round 1 too. Against test 98's
  captures, its flat colour is the same, and its 貳試合目 and 開始 differ by a mean of 0.23 and 0.14 of 255. Before round 1 it
  shows the stage's clear colour, not the game's white. It does not draw the free battle's "×".

  Between the letterbox bars (rows 32–239), the 參試合目 capture matches ID13709 anim 3 drawn from the file to a mean of
  0.004 levels, with no pixel more than 16 levels apart. The bars cover rows 0–31 and 240–271 in both the capture and
  the engine's frames. **Checked** live (test 91): a free battle starts with both characters' intro scenes. Next come
  "×" (吸血鬼 koyomi vamp. × 蟹 hitagi crab.) for about 0.9 s, 壹試合目 for about 0.8 s, and 開始 for about 1.3 s, followed by
  rock-paper-scissors. ID13709's anims 0 and 5 draw the × mark and the card's colour; the two titles come from the
  player cards (`FUN_000710c0`, read from the code). Drawn from the file, anims 0 and 5 differ from the "×" capture by a
  mean of 4.3 levels over the frame, and the only pixels more than 16 levels apart (3 % of the frame) are the two titles
  (test 91). Anims 4 and 5 drawn on frame 0 match test 90's capture of 開始 to a mean difference of 0.002 levels (drawn
  from the file, test 91). The steps (read from the code, 2026-12-10): `FUN_000710c0` is given the round (battle +0x2C)
  and a flag for a battle with a chapter or other-battle number. Without the flag it shows anim 0, anim 5 and the two
  player cards (anim 2 and 3 of their files) and counts 30 (state 1); with it, it starts at the round's card. The
  round's card is anim round + 1 (`FUN_00071200`), so round 3 is anim 3 (參試合目), timed as the others. When a card's count
  of 30 reaches 28, tone 0x1C plays; at 0 the next card shows: the round's card after "×", then 開始 (anim 4 and 5,
  `FUN_00071258`, state 4). When 開始's count ends the widget only marks itself done (state 0); 開始 stays shown on its
  frame 0 until the battle hides the title (`FUN_000694c0` → `FUN_00071134`): in a battle with a chapter or other-battle
  number, `FUN_00043398` case 4 on the first update it finds the title done; in a free battle, case 6, once the
  rock-paper-scissors file is loaded and both sides are in step. The engine ends 開始 after its 31 updates.
- **Round card** (ID13733, HUD +0x74, `FUN_0007168c`; shown by `FUN_0006a094`): the card at a round's end, for example
  壹試合目 / 勝利 / 壹. Its anims are 0 壹, 1 貳, 2 敵, 3 勝利, 4 勝者, 5 (empty) and 6–8 壹/貳/參試合目 (drawn from the file). Three show
  together: the winner's (0, 1 or 2), anim 3, and anim 6 + the round, counted from 0. They are 301 frames long, their
  size and place drift slowly, and they do not fade.
  The battle screen hides on the same update, the loser's line's frame 49 (tests 98 and 99;
  [battle-flow.md](battle-flow.md#between-rounds)). **Checked** (test 98): the anims drawn from the file fit the
  captures with their frame 1 on the card's first update (mean error 0.2–0.8 of 255). The engine draws the card the same
  way (`hud::items`, `hud::CARD_SHOWS`). Its side 1 is always a CPU, so it never shows 貳.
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
  game's to the pixel. Test 102 compared side 1's 壹連, which is drawn 300 pixels to the right: the engine's play-in
  matches the game on all 14 updates. The engine shows the count and the glow from the update before each combo line's
  scene, and it draws the glow's play-out (since test 99; [Hand cards](#hand-cards-id13711)).
  More from the code (2026-12-10; keys read from ID13707):
  - *Play-in*: each digit anim (5, 16–25) moves from y 89 to 100 over frames 0–7 while its height shrinks from 2×
    to 1×, with a blue flash that turns white by frame 9 and is gone by 14; it holds frame 19. 連 (anim 4) is one
    still frame. Each new count first hides every count anim (`FUN_0006f80c`: 4, 5, 14–25).
  - *Side 1*: both sides share the same anims. A count for any side but the local player's (widget +0xC, setup
    word 1) is offset by (300, 0), so a count for one side replaces the other's.
  - *Past 19*: the ones kanji is anim 15 + n % 10 and the white 拾 (25) shows for every count from 11, so 21–29
    look like 11–19. For 20, 30, … the "ones kanji" is anim 15, the small tens digit, which is then played over
    frames 0–19 after its frame is set, a glitch. The small digits give the count: anim 14 frame (n % 10) − 1 (10
    for 0) and anim 15 frame (n / 10 % 10) − 1. At 100 and up the tens wrap. A combo can go past 9: test 88 played
    a 16-line combo live (KYM's deck rewritten with 25 lines of combo step 2 or more, the gauge held at 1000). The
    count showed a red 拾 over a small 10, then a white 拾壹 over 11, as the code reads. The engine draws counts 1–19
    only.
  - *Glow play-out*: at the combo's end `FUN_0006f3f0` plays anim 2 over frames 20–29 once, and hides the count at
    the same moment. Test 99 (run e1) saw it on 9 updates. Its alpha rises from 0.5 to about 1 over those frames (it
    does not fade out); the update that stops it hides it (`FUN_0006eef4`).
- **Name plates** (ID13661–13681, HUD widget +0x24: `FUN_0006d9f8`, `FUN_0006db14`): each file has six anims; anims
  0–2 sit at the left edge, 3–5 at the right, both at y 122–138: the character's name in white, for example 阿良々木
  暦. At a round's start, after the title (`FUN_00043398` case 0xE, `FUN_00069790` → `FUN_0006dd3c`), side 0's
  plate plays anim 0 and side 1's anim 3 for 90 frames; then `FUN_0006ddac` swaps them for anims 2 and 5. But
  the plates are never seen: each round's start first hides the widget (case 3, `FUN_000698c0`, through its
  vtable +0x34; a widget draws only while its word +0 is set and +4 is clear, `FUN_0006b40c`), and no code shows
  it again. **Checked** (tests 38 and 102): in the tutorial, and in three normal matches, the widget runs its 90 frames
  with +0 = 0 and nothing is drawn.
  The engine does not draw them.
- **Button prompts** (ID13659, HUD widget +0x3C; the engine draws them for side 0). The game starts them only for
  the side the player holds (`FUN_000307c8`: `FUN_00069f1c` when the press's side is the local one). The widget
  runs a mode at +0x10: 1 a combo's sequence (`FUN_00071dc8`), 2 a timed press (`FUN_0007203c`), 3 the counter's
  press (anim 0x32, `FUN_0007226c`), 4 the 12-press race (anims 51–73; `FUN_00072370`, `FUN_0007319c`,
  `FUN_00072418`; its frames in [battle-flow.md](battle-flow.md#specials), test 69). The engine draws the race's
  start (0x33, 0x36 to 0x39), its timer (anim 0x3A) and 12 prompts (0x3E–0x49), and its result (0x34 for a win, 0x35
  with the prompts on frames 50–80 for a loss) for 45 frames. Its frames were compared with the game's in test 99
  (below). It also draws the side markers (`FUN_00072b94`): each side's on its next prompt, at the prompt's (anim 0x3E +
  n) node 0x124 + n, from the race's start, moved with each press and hidden at 12 and at the result; 0x3D for the CPU's
  side (widget +0x28, `FUN_00030a6c`), else 0x3B for side 0 and 0x3C for side 1 (test 71). The game takes a marker's
  place from the node once per press; the engine reads the node at the prompt anim's current frame. Both give the same
  place: the nodes hold still on frames 0–60 of each prompt anim and move only on the loss's frames 61–80, when the
  markers are hidden (read from ID13659, test 72). The race starts once its scene, the counter line, has ended
  (`FUN_00036064`): 2 updates after that scene is finished (7 of 7 times, tests 97 and 98). The engine does the same
  (`battle::Input::starting_at`). The race prompts' frames (read from the code, 2026-12-10; `FUN_0007319c`,
  `FUN_00072418`, `FUN_000724b8`):

  | When | Prompt anim 0x3E + k |
  |---|---|
  | the prompts appear (after 0x39 ends) | each loops 4 frames by its button, chosen once: button 0 frames 20–23, 1 0–3, 2 30–33, 3 10–13; the prompt at the local side's count, which is 0 then, loops the lit range instead (25–28, 5–8, 35–38, 15–18) |
  | a local press | that prompt plays 40–48 once and holds 48; no other prompt changes, and the next prompt is not lit (the side's marker moves to it) |
  | a loss | all 12 show and play 50–79 once, holding 79 |

  The timer 0x3A plays frames 0–239 once; tone 0x1F plays as the prompts appear and when the timer shows frames 30
  and 60, and 0x20 at 90.

  **Checked** live (test 98's run A, every update logged; measured in test 99). Counted from the update that sets state
  0xD (0), the backdrop shows on 0, the side texts on 30, the ring on 60 and 開始 on 120. The prompts, the timer and the
  markers show on 152. The timer turns from 3 to 2 on 182 and from 2 to 1 on 212. A race with no key pressed ran its
  full time and showed its loss on 393. State 0xE came on 438, and the next line started on 439. A race side 0 won
  showed 勝 on 280, with the 12th press; state 0xE came on 325, and the next line started on 326. The lit prompt loops
  4 frames and the markers 11. In a race after a lost one, neither marker showed until its side's first press.

  The engine follows these frames since test 99, except for the late markers: a second race does not happen in normal
  play. Its frames differ from the game's by at most 0.5 of 255 in the parts compared. Test 102 compared a lost race,
  played in a test build of the engine, with the one in test 98's run A. All its frames fit, with a mean difference of
  1.4–2.5 of 255, though the scenes behind the two races differ. The broken prompts are gone after their frame 79,
  before the result ends.

  Anim 49 is 割込, shown for a cut-in (choice 3, `FUN_00071fdc`; [battle-flow.md](battle-flow.md), read from the
  code). 割込's tone 0x1A and anim 49 (frames 0–35) start on the cut card's scene frame 46, and the cut-in card's
  scene starts on its frame 52 (read from the code; seen live in test 99). **Checked** live (test 85): the game called
  `FUN_00071fdc` and played 0x1A with the cut card's scene counter on 45, which is shown frame 46, as the battle reads
  the counter before the scene steps (test 55). The engine plays both so for a cut-in (choice 3) only
  (`battle::CUT`, 52 frames). A special interrupt (choice 4) cuts the card after 50 frames, without 割込
  (`battle::SPECIAL_CUT`; [battle-flow.md](battle-flow.md#drawing-and-the-cpus-choice)).
  - *The first frame drawn* (test 99, seen on the prompts, the hits, the race's result, 割込, 成功 / 失敗, the combo
    count and side 1's banner). An animation that the battle code starts has stepped once before it is first drawn,
    so it shows its frame 1 first. One that starts on the update before a scene is on frame 2 at the scene's frame 0.
    An animation that a widget starts itself, such as the race's prompts and timer, shows from its frame 0.
  - *Timed press* (`FUN_0007203c` with the key 0–6, the press's frame and the wide flag; update `FUN_000729bc`). A
    timer counts down from the press's frame. At 39 the button shows (`FUN_00072ea4`: key 0 △ anim 6, 1 ○ 4, 2 ✕ 5,
    3 □ 7, 4 L 8, 5 R 9, 6 L+R 10) with its backing (11 for a face button, 12 for L or R, 13 for L+R). At 22 the
    rings show (`FUN_00072690`: 14 and 15, a ring closing in over 22 frames; the wide window's 21 instead, a red
    ring of 連打, "mash"). The result (`FUN_00072088`): a landed press plays 19 (the wide window's 20, 打) and
    flashes 16 (17 for L or R, 18 for L+R) for 3 frames (`FUN_0007276c`), with sound effect 4 + the press's number
    (5 / 6 / 7 for presses 1–3: the attacker's step, which `FUN_000307c8` keeps at +0x60), 0x17 for the wide window
    on its landing press and on each right press after it (test 87: 0x17 seven times, from `FUN_00072088` through
    `FUN_00069f44`); a press missed by a key plays sound effect 8. A press not made at all plays none (the
    calls come only from a key). Either result hides the button and backing,
    except in the wide window. In the wide window each further right press after the landing one plays 20 again
    (`FUN_00030efc` state 2). `FUN_000721f0` hides all but 19 and 20 on the frame the press is decided, or for the
    wide window when it closes (test 55), as the engine does. **Checked** (test 99, run c1, every update logged): a
    press sent through the debugger registered 4 updates later. The hit first shows its frame 1, on the update the
    button goes, and the flash shows for 2 updates. The hit then plays on into the next scene. Drawn on the same
    frames, the engine differs from the game by 1.0–3.2 of 255 on the narrow prompts, 0.6–1.7 on the wide one, 0.1–1.2
    on the burst (打) and 1.2–2.1 on the hit in the next scene.
  - *Sequence* (`FUN_00071dc8` with n = 0–3 and the buttons; `FUN_00072c60` lays it out). Its n + 2 buttons move
    left by 90 / 60 / 30 / 0 pixels for n = 0–3 (anims 22–46). Slots 22 to 23 + n play frames 0–38, icons 30 − n
    to 31 a button's range (△ 50–73, ○ 0–23, ✕ 75–98, □ 25–48), each fading in. Button k is i = 3 − n + k: landed
    (`FUN_00071e50`), its icon 27 + i gives way to 32 + i (a burst) and 37 + i (a small 成功 mark), with sound effect
    0x18; missed, 42 + i shows, with 0x19. 15 frames after the last button or the miss (`FUN_000727ec`), 成功 (47)
    or 失敗 (48) plays frames 0–34 (sound effect 0x2E / 0x2F), the slots play 40–49 and the icons hide; when 47 or
    48 ends, all of it hides. The prompt widget is the battle screen's, not the scene's, so a landed press's hit
    (19 / 20) and its flash, and 成功 / 失敗, play on into the next scene (read from the code); the engine draws them
    so since test 81 (`hud::View::carried`). **Checked** (test 99, runs d1 and e1): 成功 first shows 15 updates after
    the last button. After a wrong button, its mark shows at once from its frame 1. 失敗 follows 15 updates later and
    shows for 34, and the slots are gone 9 updates into it. `FUN_00071dc8` starts the sequence on the previous scene's
    last frame (test 55), so its slots and icons are on their frame 2 at the line's frame 0. Since
    test 102 the engine also draws them from the previous scene's last frame on (`hud::Prompt::before`).

    The rule (read from the code, 2026-12-10): the sequence starts (`FUN_000301f8` → `FUN_00069eac` →
    `FUN_00071dc8`, only for the local side) in the same update and the same branch of `FUN_0003829c` that starts the
    combo line (`FUN_00037264`, `FUN_0003736c`, `FUN_0003c5dc`). That branch runs once both sides' step codes 0x19 and
    0x1A have come in (`FUN_0003581c`, `FUN_000358cc`). The battle reads the scene counter before the scene steps, so
    that update shows the previous scene's last frame. That branch needs the battle's +0xC at 1. `FUN_0003676c` runs on
    every battle update, before the state switch, and sets +0xC (read from the code). At 0 it waits until every
    preloaded slot (2–38) has its scene ready (`FUN_00031fd8`, `FUN_00055ce8`), posts events 0x11 and 0x12 for side 0
    and side 1 (`FUN_000356f8`), and stores 1 once `FUN_000357a8` sees both. The slot-play helpers store 2; at 2,
    `FUN_0003676c` calls `FUN_00037a84` and stores 0. Test 88 caught 38 stores of 1, in states 1, 3, 7, 9, 0xA, 0xB, 0xC
    and 0xE. Live (test 55), each right button played 0x18, a wrong one 0x19, and 成功 / 失敗 0x2E / 0x2F followed.
  - The sound effects are tones of the common bank (bank 1, `es_s_btl`): each of these functions plays them with
    `FUN_00006c4c(DAT_00174fb8, 1, id)` (read from the code). The engine plays them with the prompt
    (`hud::Prompt::sounds`): in `--out`'s `audio.wav` and in `--window` ([testing.md](testing.md), test 42). Live
    (test 53), a landed press 1 and 2 queued 5 and 6, the wide window's landing press 0x17, and a press made 20
    frames early 8, each on the update where the press was decided.
  - Each effect number is the tone of that number in `es_s_btl` (ID08611.phd): `FUN_00006c4c` passes the id on
    unchanged (`FUN_0000fa98`). The battle screen's tones, by sample (counted in the files, 2026-12-10; 22,050 Hz
    unless noted):

    | Tone | Played by | Sample | Length | Volume (word 8) |
    |---|---|---|---|---|
    | 3 | the hand's choice | 48 | 5.16 s | 2000 |
    | 4, 5, 6, 7 | a counter's △, presses 1–3 | 38, 39, 40, 41 | 3.23, 2.38, 2.62, 2.69 s | 3200 |
    | 8 | a press missed by a key | 52 | 0.71 s | 3200 |
    | 0xA, 0xB | the race won / lost | 53, 55 | 2.51, 2.02 s | 3200 |
    | 0x14 | a gauge set higher | 43 | 1.53 s | 3200 |
    | 0x15 | a gauge set lower | 0 (8,000 Hz, 80 bytes) | 0.02 s, near silent | 3200 |
    | 0x16 | a gauge reaching 1000 | 74 | 1.18 s | 3200 |
    | 0x17 | the wide window, race presses, a combo line, a rock-paper-scissors pick | 46 | 0.80 s | 4000 |
    | 0x18, 0x19 | a sequence's right / wrong button | 1 (24,000 Hz), 34 | 0.89, 0.66 s | 3200 |
    | 0x1A | 割込 | 31 | 1.83 s | 3200 |
    | 0x1C | the round title's cards | 18 | 0.99 s | 2000 |
    | 0x1F, 0x20 | the race's count-down | 75, 76 | 1.04, 0.77 s | 3200 |
    | 0x2E, 0x2F | 成功 / 失敗 | 72, 73 | 2.16, 1.05 s | 3200 |

    The battle code's other callers of `FUN_00006c4c` are in
    [audio-format.md](audio-format.md#how-the-game-plays-sound).

  **Checked** (test 39): live, KYM's timed presses show the button, the closing ring and the wide window's 連打 ring
  as the engine draws them at the same scene frames; the live combo's sequence (test 37's shots) shows its slots,
  bursts and 成功 where the engine draws them. The press frame t is the scene's frame + 1 (test 55); the engine
  keeps each press on the scene's clock ([battle-flow.md](battle-flow.md#specials)).
- **Subtitle**: the played line's text at (240, 268), size 20, white with a black outline (`FUN_00037264`,
  `FUN_0006d880`). (240, 268) is the centre of the line box's bottom edge. Drawn at size / 24 of the font's pixels:
  a scale of 0.83 matches a game frame (**checked**, test 31). It is not typed out. The text keeps its line breaks:
  it splits at every second break into at most 3 pages (`FUN_00022320`; the rest is dropped). Each page but the
  last shows until the text object's page counter (+0x43C) passes line +0x0A, or 12 when +0x0A is 0 or less
  (`FUN_0006d92c`, `FUN_000214b0`, read from the code). In the line files, 3,555 of the 3,567 texts of one or two
  rows have +0x0A = −1, and 181 of the 182 longer ones have 60–270. Live, the counter stepped once per update (30
  times a second), 2 ahead of the line's scene frame (**checked**, test 92: the counter was read from memory beside
  the scene player's frame, +0x10, over 5 plays). It kept counting after the scene player's frame had stopped on
  `END`. KYM line 211 (line +0x0A = 160) turned to its second page when the counter passed 160, 159 updates after its
  scene started, while the scene player's frame stood on `END`, 120 (test 92). The subtitle does not appear until the
  font has rendered the page (`FUN_00021628` waits on `FUN_00021ee8` → `FUN_0002d804`, read from the code). Each page
  has a list of text runs at +0x14 to +0x18 (page 0's offsets in the text object; pages are 0x108 bytes apart).
  Each run is drawn into an image of its own ([font-format.md](font-format.md#drawing)). The page's row list
  follows at +0x20 to +0x24. Each row's first word gives how many runs it takes, in order from the run list
  (`FUN_00023d88`), so one row can hold several runs. `FUN_00021ee8` reports the page ready once `FUN_0002d804`
  finds every run ready. `FUN_0002d804` follows the run's +0x10 to an object whose +0x14 holds a list, and reports
  the run ready once every entry of that list is non-zero. Other code fills that list. `FUN_0002d874` (the run's
  width) and `FUN_0002d998` (its height) treat each entry as an object with a 16-bit width at +0x10 and height at
  +0x12 (read from the code, test 95):
  - With the run's +0x1C at 0 or below and its +0x40 not 1, the width is the widest entry's. The height is the
    first entry's height times the number of entries, plus the run's +0x20 between entries.
  - With +0x1C above 0 and +0x40 not 1, the widest entry's width is scaled by +0x1C / the first entry's height,
    and each entry's height counts as +0x1C.
  - With +0x40 = 1, only the first entry counts. When +0x1C is above 0, the width is +0x1C and the height is the
    first entry's height times +0x1C / the first entry's width; otherwise both are the first entry's.

  Once the page is ready, `FUN_000214b0` sets its flag at +0x68, and `FUN_00021628` draws nothing while that flag
  is clear (read from the code). A row can hold more than one run because some characters are drawn as a run of
  their own: `FUN_000229d8` ends the current run at each character `FUN_000226bc` picks. For horizontal text
  (object +0x74 = 0) those are 52 characters, among them （ ） ！ ： ・ 目 中 日 口 and 回
  ([font-format.md](font-format.md#drawing)). KYM line 151 ends in ！, so its one row is two runs.

  With every update logged (test 94, 6 lines), the subtitle object's page 0 flag cleared on the update before the new
  scene's frame 0, while the old scene still showed. The flag was set on scene frame 4 when the page held one run, and
  on frame 5 when it held two or three. VRAM captures show KYM line 151 first on frame 5, the frame its flag was set. A
  second test session polled memory without breakpoints (about 8 polls a second). It saw the flag set on scene frame 2
  for a line with one run and on frame 4 for one with three: 1–2 frames sooner than with a pause at every update. By the
  code, the font's work is counted in updates ([font-format.md](font-format.md#the-fonts-pace)), so the pauses should
  not delay it. Why the two sessions differ is not yet known. Test 92 had counted 8–14 frames, from captures about 6
  frames apart.

  Test 99 logged more lines, and the frame depends on the text. Each of these lines gave the same frame every time
  (tests 94, 95 and 99). KYM's lines 150 and 151 and TUB's lines 49 and 52 were told apart by their own scenes (KYM 71
  and 61, TUB 52 and 53):

  | Line | Characters | Runs | Frame | Times seen |
  |---|---|---|---|---|
  | TUB 45 | 12 | 1 | 3 | 2 |
  | TUB 52 | 18 | 1 | 4 | 6 |
  | TUB 49 | 19 | 1 | 4 | 3 |
  | KYM 151 | 17 | 2 | 5 | 4 |
  | KYM 150 | 30 | 4 | 9 | 4 |
  | KYM 152 | 47 | 9 | 15 | 1 |

  0.23 frames a character plus 0.55 a run, rounded down, gives the logged frame for all six. That is a fit, not a rule
  read from the code. In the common scenes, where the log does not show which line played, one-run lines came on frames
  2–5. One came on frame 20: the first card of round 2 in run c1.

  Test 101 read the rule itself from the code ([font-format.md](font-format.md#the-fonts-pace)). It gives all of these
  frames, the 20 too: at a round's start, the hand's 34 card texts are drawn before the subtitle.

  A page's rows are left-aligned in a block centred on x 240 and stack upwards from the line box's bottom
  (`FUN_0006d5f8`: block anchor 2, bottom anchor 1, rows left-aligned by default; read from the code, 2026-12-10;
  [font-format.md](font-format.md#drawing)). `FUN_00024088` places rows size + 2 + 8 · size / 24 = 28.7 pixels apart at
  size 20, with the last row's top 22 pixels above y 268 (read from the code, 2026-12-10). Game frames confirm this
  layout (**checked**, test 92): KYM line 211's two rows on page 1 sit at y 221–234 and 250–263, both starting at x 82,
  and line 150's two rows sit at y 220–235 and 249–263, both starting at x 69. Test 33's fit, 26 pixels apart and
  centred, was wrong. The engine draws the subtitle in `--battle --out` and `--battle --window` over each scene whose
  line has text (the round-start line and some replies have none). It shows the subtitle from the scene frame that the
  fit above gives (`hud::subtitle_shows`, a shortcut; test 99), using these pages (`hud::subtitle_page`) and rows. It
  takes the subtitle down when the game does: 3 updates after the scene is finished when a new turn follows, else on the
  update before the next line's frame 0 ([battle-flow.md](battle-flow.md#the-round)). In test 92, the engine's two rows
  for KYM line 150 land within a pixel of the game's in x and y, except that the second row ends 3 pixels further right
  (x 193 against the game's 190).
- **Match end** (`FUN_00035a84`): 壹 / 貳 or 敵 by the winner, with 勝者.
- **Rock-paper-scissors** (ID13705, HUD widget +0x20, made by `FUN_00069558` once the file is loaded; read from the
  code and the file, 2026-12-10). It decides who attacks first in a free battle (setup words 7 and 8 both −1); none
  of the 28 setups in the EBOOT is one, but フリー対戦モード starts one (test 87). Tests 90 and 91 captured this
  widget live; see the check after the flow. Its anims:

  | Anim | What it is |
  |---|---|
  | 0 | a white flash over the screen: opaque on frame 0, half on 1, clear on 2 |
  | 1 | the green background with 拳遊ビ |
  | 2, 3 | 不戰勝, 再戰 |
  | 4, 5, 6 | side 0's hand, 石 / 鋏 / 紙, from the left: in over frames 0–8 (from x −230, past +18, to 0), held to 110, out over 110–119; frames 120–209 the loser's, held and turned grey over 120–124 |
  | 9, 10, 11 | side 1's hand, the same from the right |
  | 7, 12 | streaks behind side 0's / side 1's hand (frames 0–119) |
  | 8, 13 | "…" for a side that made no choice |
  | 14 | the side labels: frame 0 壹 / 貳, frame 1 壹 / 敵 |
  | 15, 16 | the 先攻 ring on the left / right |
  | 17 | the choices round (240, 148): △ (top) 鋏, ○ (right) 石, □ (left) 紙, ✕ (bottom) ?; in over 0–9, a loop of 11–109, out over 110–118 |
  | 18 | speed lines, 17 frames |
  | 19 | 強制終了 イイ加減ニシナサイ |
  | 20 | the letterbox |

  Input (`FUN_0003e068`): ○ picks 石 (0), △ 鋏 (1), □ 紙 (2), ✕ a random one (3, random % 3); tone 0x17 for a
  person's pick. A CPU picks 3, silently, on the first frame a pick is taken. A pick is taken only in states 1 and 2
  and only once per side (`FUN_0006fb78`). The flow (`FUN_00043398` cases 4–0xD, the widget's update
  `FUN_000702ac`):

  1. After the round title (case 6): anim 0 plays, 17 plays in (`FUN_0006fa58`, `FUN_0006ff28`); state 1. A side
     that picks plays 17 out.
  2. Case 9 (`FUN_0006fc34`): 1, 20 and 14 (frame 1 against the CPU, mode 0) show, and a timer starts at
     max(15, 60 − 10 × draws so far); state 2. The picks show when the timer ends or both sides have picked
     (`FUN_0007055c`): 18, 7, 12 and each side's hand (or 8 / 13) play from 0, the winner's 15 / 16 plays, and each
     side that picked plays its character's voice 0xF3A + n on stream 2 / 3 (`FUN_000342fc`); state 3.
  3. When anim 7 reaches frame 19 the result is kept (`FUN_0006fe98`): the winner goes first; a side that did not
     pick loses; no pick on either side, or the same pick, is a draw. After 15 frames (none on a draw,
     `FUN_000708a4`): 不戰勝 for a win by no pick, the loser's hand at frame 120 and its streak hidden, or 再戰 for
     a draw.
  4. A draw replays the hands and streaks from frame 110 (`FUN_00070a70`); at anim 7's frame 119 it starts again
     from step 1. The 20th draw shows anim 19 for 30 frames and ends the battle (`FUN_0003240c`). Otherwise the
     widget waits 30 frames and is done (state 8); case 0xD hides and frees it (`FUN_000695f4`).

  **Checked** live (tests 90 and 91). Anim 17 of ID13705 loops over frames 11–109 without moving, so its frames 11,
  13, 16 and 18 each gave the same fit. Drawn on those frames, it matches test 90's capture of the four choices over
  HTG to a mean difference of 0.30 levels across the 4,703 pixels it covers opaquely (drawn from the file, test 91).
  Test 91 saw the flow in order: anim 17 over each character's
  scene after 開始, then the green 拳遊ビ card (anim 1) with 壹 / 敵 (anim 14) and the choices. Side 0 made no choice
  and got "…" (anim 8). Side 1's 紙 came in from the right with the 先攻 ring (anim 16), followed by 不戰勝 (anim 2)
  (test 91).

  The engine does not draw it; it has no free battles.
