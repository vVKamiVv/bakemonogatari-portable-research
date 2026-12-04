# The battle screen (HUD)

The battle screen is drawn from sprite files in the [`#AMA` format](sprite-format.md). They are unnamed files of
the `menu` group. A HUD manager plays their animations and sets their frames from the battle's values. The engine
draws the bar, the gauges, the bar-tip icon and the hand (`engine/src/hud.rs`), and the subtitle and the front card's
text with the game's font ([font-format.md](font-format.md), checked in tests 31 and 32).

Found from the EBOOT (module addresses, base 0x08804000 at run time). Marks: **checked** = compared with a frame
of the running game ([testing.md](testing.md), tests 30–32, 2026-12-04); **read** = read in the decompiled code, not yet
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

The battle eases the bar to a new value over 30 frames (`FUN_00037114`) and the widget eases after it in 5 more
(read). When battle +100 is set, the strip shakes by ±2 pixels for 10 frames (read).

**Bar-tip icon** (the player side's icon file): its anim 0 is an invisible node whose frame is the bar's frame, so
it moves along the bar ((60, 15) at frame 0, (240, 15) at 100, (420, 15) at 200). Anims 1–14 are drawn at that node
(`FUN_0006eccc`; **checked**: the face sits on the bar's middle at bar 0). Which anim plays (read):

| State | Anims |
|---|---|
| bar pushed towards the player's side | 2 + 6; 14 for the player's combo, 13 for choice 3 |
| pushed against it | 3 + 7, and 8 when the push is 300 or more |
| the player's special running | 12 |
| match won / lost | 4 + 9 / 5 + 10 |
| the player's gauge becomes full | 11 |

The engine draws anim 1, looping frames 0–15, in every state.

## Gauges

ID13713 (`FUN_00073d4c`, called with each new gauge value): anims 0–2 are the player's ring at the top left,
3–5 the other side's at the top right.

| Gauge | Shown |
|---|---|
| under 500 | ring 1 at frame gauge × 180 / 500 |
| 500–999 | ring 1, and ring 2 at frame (gauge × 180 − 90000) / 500 + 1 (at most 180) |
| 1000 | the full glow, looping frames 20–108 |

**Checked**: gauge 104 shows a small orange arc and 500 a green half ring, as in the game. Ring 1 keeps the frame of
the last value under 500 that the shown value passed. The shown value moves 10 a frame towards the gauge, playing
sound effect 0x14 when it rises and 0x15 when it falls (read).

Labels: anim 10 is the player's, anim 11 the other side's. Frame 0 is 壹 (01), 1 貳 (02), 2 敵 (com) (**checked**:
壹 and 敵 in the tutorial). With a full gauge the player's label is hidden and anim 12, a △ glow, loops frames
0–9. Crossing 250 or 500 plays anim 6 / 8; reaching 1000 plays anim 7 / 9 and sound effect 0x16. Anims 14 / 15
mark a side whose special is used up (player +0x28) (read).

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
it as a combo (or a counter-capable card), ✕ puts the front card back and draws a new one, ending the turn with no
card, △ starts a special. Up hides or shows the HUD, down the subtitle.

**Matchup banner** (read): after the player's card, the big type icon (anims 13 / 19 / 25, frames 10–64), then
anims 46–53: 47 win ×1.2, 48 lose ×0.8, 49 draw; 51 / 52 when the line's against-percent is above / below 100.
The other side's card uses anims 54–61 and icons 14 / 20 / 26 (`FUN_00075f50`). In the game it shows, for example,
石 and 紙 with "属性: ✕" and "相性: ○" (**checked**: it appears after a card; its frames are not yet compared).

## Other widgets (read)

- **Round title** (`FUN_000710c0`): in a free battle "×" with both player cards for 30 frames, then
  壹/貳/參試合目 for 30 frames, then 開始 for 30, each with sound effect 0x1C. These animations are shown, not played,
  so each shows its frame 0.
- **Combo counter** (`FUN_0006f438`): ID13707 anim 4 連 with anims 15 + n (壹…) for n + 1, anim 25 拾; 300 pixels
  to the right for the other side. Anim 2 frames the combo: in 0–9, loop 10–19, out 20–29.
- **Button prompts** (ID13659, `FUN_0007203c`): a timed press shows its button 39 frames ahead (code 0 △ anim 6,
  1 ○ 4, 2 ✕ 5, 3 □ 7, 4–6 L / R / L+R 8–10) and its timing rings 14 + 15 at 22 frames (21 for the wide window);
  a hit shows anim 19 (20). A combo's button sequence uses slots 22–26 and icons 27–31; 成功 / 失敗 are anims 47 / 48.
  The 12-press race uses anims 51–73.
- **Subtitle**: the played line's text at (240, 268), size 20, white with a black outline, typed out at line +0x0A
  frames per character (12 when 0 or less) (`FUN_00037264`, `FUN_0003736c`). (240, 268) is the centre of the line
  box's bottom edge. Drawn at size / 24 of the font's pixels: a scale of 0.83 matches a game frame (**checked**,
  test 31). The engine draws it in `--battle --out` and `--battle --window` over each scene whose line has text (the
  round-start line and some replies have none). It shows the whole text from the scene's start; the typewriter
  effect is not yet drawn.
- **Match end** (`FUN_00035a84`): 壹 / 貳 or 敵 by the winner, with 勝者.

## Not yet known

- The rock-paper-scissors widget's animations, and when the versus intro appears.
- Where the text size becomes a scale (the card text fits 13 / 20, the subtitle 20 / 24), the subtitle's timing,
  and which sound each effect number is.
- Whether the round title really stays on frame 0.
