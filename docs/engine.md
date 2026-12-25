# Kamimashita Engine (`engine/`)

The Kamimashita Engine is the native PC reimplementation, a Rust program. It plays battles in a window, from the game's
title, main menu and story list. It draws the stage, the moving characters, the camera, the scene sprites and the battle
screen from the game's own files. It can also play single scenes (`SCENE_<CHR>.amb`) and the game's movies. It uses
[wgpu](https://wgpu.rs) for the GPU (Direct3D 12, Vulkan or Metal) and has no other runtime dependencies. It decodes the
movies' H.264 with the `openh264` crate (0.9.10, BSD-2-Clause), which builds Cisco's OpenH264 from source into the
program. H.264 may be covered by patents in some countries.

It reads the game straight from the ISO, a copy of the whole game disc in one file; nothing has to be extracted first.
It also decrypts the ISO's EBOOT, the game's program file, itself ([release.md](release.md#the-eboot)). With an `.iso`
beside the program no option is needed, and the program opens the game's title (`--menu`). The examples below name the
ISO.

Play Hanekawa's tutorial line (talk line 49: scene 52 with its lip-sync; Hanekawa is side 0 with role 1, as in
the game) and write every frame:

```
cd engine
cargo run --release -- --iso bake.iso --stage CLS \
    --char TUB --char KYM --line TUB:49 --role 1 --out frames
```

Or set a view up by hand:

```
cargo run --release -- --iso bake.iso --stage CLS --preset 14 \
    --char TUB:TUB_KIH_04_SML_000_2 --char KYM:KYM_KIH_00_NML_000 --camera TUB_EX:3 --frames 60 --out frames
```

| Option | Meaning |
|---|---|
| `--iso FILE` | the game's ISO. The engine reads `rom/rom.cpk` (the files, read through its TOC and ITOC, CRILAYLA undone; `disc.rs`), `rom/exrom.cpk` (the story's movies and their sound, read through its ITOC), the font and the EBOOT, which it decrypts (`eboot.rs`). The EBOOT holds the file registry, the tables and the ID arrays. At start the files' names are matched to these arrays, as `name_map.py` does, in about a second (`names.rs`). Default: the first `.iso` beside the program, else in the current folder |
| `--eboot FILE` | for research, not needed to play: a file to use in place of the ISO's EBOOT. It can be encrypted, as on the disc, or decrypted (PPSSPP's dump `NPJH50605_EBOOT.BIN` or the patch tool's `EBOOT_dec.BIN`) |
| `--stage S` | stage number or name (NSP, CLS, …; [stage-format.md](stage-format.md)) |
| `--preset N` | scene preset: layout, clear colour, fog and, without `--camera`, the stage camera |
| `--layout N` | use another layout than the preset's |
| `--char CHR[:MOTION[:x,z,yaw]]` | a character, optionally with a motion from `rom/chara/<CHR>/MOTION` (default: its standing motion, motion number 0) and a place (default: the battle formation, x = −5 / +5 turned 45° towards each other, read from the running game) |
| `--scene CHR:N` | play scene N of `SCENE_<CHR>.amb` as side 0; the first `--char` is side 0, the second side 1. A scene that sets no camera or no motion keeps those of the scene before; run alone, it shows preset 0's camera and the standing motions |
| `--role R` | side 0's role (0 or 1; side 1 gets the other). Role 1 uses the commands' alternate and mirror arguments, and starts the two characters in each other's places |
| `--lip ID[:ROW]` | the lip-sync line of the scene's voice, which the talk line picks (not the scene): index in side 0's `rom/clipper` list and mouth row (default 0). Scene 52 of the tutorial: `--lip 4` |
| `--line CHR:N` | play talk line N of a character ([talk-lines.md](talk-lines.md)) instead of `--scene`/`--lip`: its scene (own or common) and lip-sync line come from the line files. Prints the line's text, voice and movie (with its file's name), draws the movie from `MOVIE_START` (also in each line of `--battle --out` and `--battle --window`), and gives `RANDOM_MOTION` the line's default-category rows (+0x6A / +0x6C). The character must be the first `--char`; with a second `--char` the listener's scene, if the line has one, runs as side 1 ([talk-lines.md](talk-lines.md)). The tutorial: `--line TUB:49` |
| `--movie A,B,C --out DIR [--frames N]` | the movie `FUN_0007a784(A, B, C)` plays (the `exrom.cpk` file in row A, B, C of the table at 0x151FB0, module address; [menus.md](menus.md#story-movies)): its frames to `DIR/frame_NNNNN.png` (480×272, `--frames` caps them) and its `.adx` sound (the table at 0x1521F0) to `DIR/audio.wav`, cut to the frames' length. The tutorial's movie: `--movie 1,0,0`; the title's: `--movie 0,0,0` |
| `--camera FILE:SHOT[:N]` | a shot from `rom/camera/FILE.amc`, optionally anchored to character N |
| `--eye x,y,z --target x,y,z --fov RAD` | a fixed camera instead |
| `--frames N --start F` | render N frames. With `--scene`: start at scene frame F, and by default run to the scene's `END`; a larger N goes on past it. Otherwise motions start at their frame F |
| `--out DIR --scale S` | PNG frames `DIR/frame_NNNN.png` (NNNN = scene frame) at S × 480×272 (S even), and `DIR/audio.wav` when the scene starts a sound (see [Sound](#sound)) |
| `--seed N` | with `--scene` or `--line`: the random numbers `RANDOM_MOTION` picks its row with (player +0x38 = N, +0x3C = N >> 16), not the game's. A `RANDOM_MOTION` with a1 = −1 takes its category from the talk line, so with `--scene` it does nothing. With `--menu`: the picks of the navigator and of its voices |
| `--window` | show it in a window and play in real time (30 frames per second) instead of writing PNGs, with the scene's sounds on the default sound device; Esc closes a lone scene window (test 83). With `--battle`: play the match (below) |
| `--background` | `--window`, but the window opens without focus, left of every monitor, and the sound device plays at volume 0. For tests that drive the window with posted key messages and read it with `PrintWindow`, without taking the desktop ([testing.md](testing.md)) |
| `--sound-tap FILE` | with `--window`: keep what the window hands the sound device (the stereo mix before the volume, so also at `--background`'s volume 0) and write it to `FILE` as a WAV when the window closes (a relative `FILE` is taken from the working folder; one it cannot write is reported and the program still exits normally, test 87); then print its length, the device's callbacks, the gaps (the device had played everything handed to it before the next callback, beyond 20 ms), the slowest callback, the clipped samples and the peak (`audio::Tap`; [testing.md](testing.md), test 46). A test hook |
| `--battle CH:BT [--seed N]` | play a story or other battle with the battle rules ([battle-flow.md](battle-flow.md#the-rules)) and print each card as `CHR:LINE`, its type factor, the bar and both gauges. Combo lines are marked `combo`, each followed by its button sequence and whether it landed. Hands are dealt as in the game: the player draws at random (`--seed` is the random state), the CPU plays its deck in order in the first round; each round deals both decks again, the CPU's at random from round 2 (test 60). Without `--out` it draws nothing; render a card with `--line CHR:LINE`. Battles after chapter 0 and the other battles deal the player a new game's deck (the save's deck 0). A battle is played as a best-of-three match: each round restarts the bar and gauges, side 1 attacks first, and both hands are dealt again with the last lines played cleared (test 60). The tutorial as a normal battle: `--battle 0:0`; the other battles: `--battle other:N` |
| `--battle CH:BT --out DIR [--frames N] [--seed N]` | also render the match's scenes as one sequence, `DIR/frame_NNNNN.png`: the round's start line (slots 17/18), each card's line, each combo line, a turn with no card (system line 32 with the subtitle "……", `battle::NO_CARD_LINE`; test 96), and the defender's reply (slot 9) after a card or a combo's last line that pushed 300 or more ([battle-flow.md](battle-flow.md#scene-slots)), on the setup's stage. A card or first combo line cut by the CPU's interrupt gets no reply. It plays its first 52 frames when a cut-in card cuts it (`battle::CUT`), and 50 when a special does (`battle::SPECIAL_CUT`; tests 94, 98 and 99); a cut-in (choice 3) shows 割込 (anim 49 and tone 0x1A) from frame 46 (test 85), and the CPU's cut-in card then plays in its own scene (test 56). `--frames` caps the total. The speaker is the scene's side 0, with its battle side as role. One scene is kept for the whole match: when the speaker changes, the characters swap list sides; each character's last pose and the camera's last view carry over into the next scene (test 100), and the old scene's tasks end there (moves, turns, camera moves, the lip-sync, the random-motion task and the sprites; `FUN_0004ef5c`, read; test 81). Each line's scene is the scene table's word for the setup's stage ([talk-lines.md](talk-lines.md#the-files)). Both characters show again at each scene's start, in their formation slots and with their faces reset, as in the game (`FUN_0004edf0`; tests 78 and 100). The stage hidden by `MOVIE_START` shows again at the next scene's start. Each scene's random numbers for `RANDOM_MOTION` come from `--seed`, not the game's. Each special's start line, press scenes and line 3 are drawn too (a press scene ends 2 frames after side 0's press lands in a narrow window, or a CPU's on its frame, when that comes before the scene's end; tests 73 and 88). After a missed press, line 4 (the 失敗 scene, CMN 112) is drawn in place of line 3, but not after a lost race (test 97). When side 0 misses a press, a CPU's special can answer and cut line 4 after 50 frames (`battle::SPECIAL_CUT`), as in the game (test 98). This happens only with `--window`, because the engine's own side 0 lands every press. After a CPU's counter, its counter line (slot 30, line 35) and side 0's line for the race's outcome (slot 33 or 34: line 41 won, 42 lost; test 71) are drawn; the listener's own scene runs as side 1 when the line has one (`scene::Player::listener`, [talk-lines.md](talk-lines.md)). Each scene lasts as in the game, and the game's wait follows it ([below](#a-matchs-timing)). A round ends with the loser's line and the round card. The match's end (the winner's line and the result pages) and the replay offer are not drawn. It prints each scene's frame range. Over each scene it draws the battle screen's bar, both gauges with their labels, threshold anims and used-up marks (🚫, played again at each later round's start; test 98), the bar-tip icon with its state anims, the subtitle, and side 0's button prompts as the engine's own side 0 lands them (a landed press's hit and a sequence's 成功 / 失敗 play on into the next scene, as the game's prompt widget is the battle screen's; read, test 81): each timed press on its frame, a combo's buttons 10 frames apart from frame 30, and a counter's race (its start, which begins 2 updates after the counter line is finished, tests 97 and 98; the 12 prompts, both sides' markers and the result; the counter line's scene goes on until the result has shown; tests 70, 71). The bar moves to its value after the scene's card as the game eases it, 30 frames after the card's scene starts; each gauge steps 10 a frame towards its value. A card's gain shows 2 updates after its scene is finished, and a special's cost on the update before its line's frame 0 (`hud::Shown::gauges`; test 99). A round's start shows them at once. At a round's start it draws the round title (ID13709), then plays the start line from its frame 0; the CPU's first card cuts it after frame 52 (`ROUND_START_CUT`; test 96). At a card or combo line, it draws the attacker's matchup banner (ID13711). It starts on the update before the card's scene, so it is on its frame 2 at scene frame 0; side 0's chosen card starts its decide 4 updates before frame 0 (`hud::lead_in`; test 99). When side 0's own scene was short, its icon and row play on into side 1's next scene (`Fx::card`; test 99). For side 0's card, up to scene frame 26, it draws the hand's decide, the hand's animation after a pick (`hud::items`): ID13711 anim 0 from frame 124 (capped at 150), the 決 emblem (anim 62) to scene frame 16, and the played card's type icon and text (the text of its line). From frame 27 the hand closes (anim 0 frames 241–253; no hand is drawn from frame 40) as side 0's icon flies in, and its 属性 and 相性 parts start on frame 37. The game's hand and banner start on the same frames (logged at every update in test 94; [battle-screen.md](battle-screen.md#hand-cards-id13711)). A combo's starter plays the same decide. A combo's next line has none: its card flies in from the update before the scene, 28 frames sooner than a plain card's. The card after it waits at the hand's place, with its text (test 99; [battle-screen.md](battle-screen.md#hand-cards-id13711)). Side 1's last type icon stays shown in later scenes until side 1's next card or the round's start (`hud::Fx::held`, test 91). The engine also hides it on a turn where side 1 plays no card, as the game does (`FUN_00075f50`, read from the code and seen live in test 96; `hud::Shown::no_card`). At each combo line it draws the combo count (ID13707: 連 with 壹…, 300 pixels to the right for side 1) and the screen's border glow. The count shows on the update before the line's frame 0. When the combo is over the count goes at once, the border plays out over 9 updates, and a card still waiting leaves over 5 (`Shown::end_combo`, `FUN_0003cfcc`; test 99). The subtitle is the scene's line text in the game's font, white with a black outline. Its rows are left-aligned in a block centred on x 240, stacked up from the line box's bottom at y 268. They show once the game's font would have drawn them: after 0.23 frames a character and 0.55 a run of characters, rounded down, at least 2 (`hud::subtitle_shows`). This is a shortcut: a fit to the frames logged in tests 94 and 99 (3 to 15), not read from the code. Before a new turn the subtitle goes 3 updates after the scene is finished, else on the update before the next line's frame 0 (test 99). Texts of more than two rows show in pages of two rows, turning when scene frame + 2 passes the line's page time (`hud::subtitle_page`, test 92; [battle-screen.md](battle-screen.md), [font-format.md](font-format.md)). Scenes whose line has no text (the round-start line, some replies) show no subtitle. `DIR/audio.wav` holds the match's sounds, side 0's prompt tones, the battle screen's own tones (`hud::Shown`) and its BGM ([Sound](#sound)) |
| `--battle CH:BT --picks LIST` | side 0's first choices, comma-separated: `N` plays the card in slot N, `cN` starts a combo from slot N, `s` starts a special; slots count from 1 (`--picks "1,c2,s"`). After the list, the engine's own rule plays (see `src/battle.rs` below). `N` on an empty slot plays a turn with no card ([battle-flow.md](battle-flow.md#scene-slots)). A pick that can't be played then (`cN` on a slot that can't start a combo, an empty one included; `s` with a gauge that is not full or a special already started in the match) stops the program with an error. The tutorial (`--battle 0:0`, seed 1) with `--picks 3,3`: KYM plays line 151, then line 63. Not used with `--window` |
| `--battle CH:BT --window [--seed N]` | play the match in a window. The battle runs in its own thread; its scenes (the same ones `--out` renders) play one after another with the same waits ([below](#a-matchs-timing)). Side 0's hand opens 4 updates after a scene is finished. The time the player takes to choose comes on top: a card's line starts 4 frames after the choice, a special's 2. On side 0's turn it waits for keys: ←/→ move the cursor over the three hand cards, Z plays the card (○ in the game), X starts a combo with it (□), C starts a special when the gauge is full and none was started in the match (△). A choice that can't be played is refused and the turn waits on. During side 0's press scenes and combo lines the keys are its buttons: Z ○, X □, C △, V ✕, A L, S R, A and S held together L + R; each press and sequence is judged by the game's rules ([battle-flow.md](battle-flow.md#specials)) and drawn as its button prompt. A lone A or S is ignored while L + R is asked. Each prompt is printed (`press ○ (Z) on frame 240`, `buttons ✕ (V) ✕ (V)`), then `landed` or `missed`; a press or sequence not made by the scene's end misses. Every non-repeat key press and release in any window mode (`--battle --window`, `--menu`, or a lone scene window) waits 2/30 s in a queue and is delivered at the start of a redraw. This matches the game's 2-update delay after the pad sample (`FUN_000e7d20`, `FUN_000c3140`, read; main menu live in test 89, battle in tests 73 and 88), so a battle press is judged on the frame it is delivered. Losing focus drops all queued keys; once delivered, an Esc that closes the window stops the redraw immediately without handling later keys or drawing another frame. In KYM's first special, ○ sent 6 frames before each narrow press (width 8, accepting frames strictly between frame − 8 and frame + 2) lands, and wrong key ✕ sent 2 frames after the wide window's due frame misses, matching the game (tests 73, 89). A press decided by a key (landed in a narrow window, or missed) ends its scene 2 frames later, as the game's does; a landed wide window plays on to the scene's end (test 73). In a counter's race (it prints `race: press` with the 12 prompts' keys and `from frame N`, the scene frame the race's frame 0 falls on; test 80) each right key makes the next prompt once the widget's 153-frame start is over (test 69; the start begins 2 updates after the counter line is finished, tests 97 and 98); a wrong key plays 0x19. The counter line's scene goes on until a side has made 12 or the race's 240 frames end, the race is decided by the game's rule (`battle::race_won`), and its result shows for 45 frames; then side 0's line for the outcome plays. The battle screen as with `--out` (the eased bar and gauges, the bar-tip icon, the round title, the matchup banner, the combo counter, the button prompts and the playing line's subtitle) is drawn over every scene, and on side 0's turn its hand: the card strip, the cursor, the front card's type icon (石, 鋏 or 紙) and its line's text, written vertically ([battle-screen.md](battle-screen.md)). On ←/→ the hand turns as the game's does (read from the code, logged once per update in test 95): anim 0 plays frames 31–34 or 41–44 and the arrow on that side its frames 10–13, one frame per update, and over those 4 updates the old front card's text fades out as the new one fades in, and the type icon changes the same way. During the hand's turn, ←/→, Z and X are ignored: the game drops ←/→ then and reads ○ and □ only between turns (`FUN_0003f0b8`). C still works, because the game reads △ whatever the hand's state (`FUN_0003dac4`; read from the code). The time bar (anim 2) fills over the hand's time limit of 150 updates, counted from the start of side 0's turn, when the engine's hand opens. When the limit runs out, the front card plays as Z would and `time up: the front card plays (○)` is printed, once per side 0's turn; if the hand is turning then, the time-out waits for the turn's end, as the game's does (`hud::TIME_LIMIT`, test 95). Z or the time-out on an empty front slot plays a turn with no card, as the game's time-out did in test 96 (from the engine's code; the window was not run in test 96). X does the same there. ←/→ move one place, also onto an empty slot (its text is "……"). The hand also opens and waits when no card is left. The front slot stays from turn to turn, and each round starts on slot 1. All of this is as in the game (test 102). The hand's details (slot, talk line, type, type factor, `combo` on a card that can start one, the line's text) are printed in the terminal. Outside the hand's turn, only the front card's text is drawn while side 0 chooses. After a pick, the hand's decide and close show the played card's text, as with `--out` (seen for one pick in the window, test 94). Esc leaves the match for the start screen. When the match is over, after the last round's card, the engine shows 勝利 or 敗北 with the rounds won, alone on the scene, and prints `match over 2-1: …` (port-only: the game plays the winner's line and then its result pages, [battle-flow.md](battle-flow.md#after-a-match); in the window the engine shows those pages only after a match from the story list). Of 敗北 only 敗 shows, because the game's font has no 北; Z then goes back to the start screen (taken from a second after the result shows, so a Z still mashed for the last prompt does not skip it). Without `--seed` each match deals from a new random state. Closing the window ends the program. Sound as in `--out` (the scenes' voices and sound effects, side 0's prompt tones as its keys land or miss, the battle screen's own tones, side 0's hand tones (tone 3 while it chooses, cut off on the pick; tone 0 on each cursor move; the chosen card's, or 23 for a combo; none for △; test 54), and the battle's BGM) plays on the default sound device; each sound starts when the window draws the frame it falls on. Played through a whole match with posted keys ([testing.md](testing.md), test 40) |
| `--battle CH:BT --window --out DIR --frames N [--keys N:BUTTON,...] [--start N] [--seed N]` | play the match as `--battle CH:BT --window` does, but open no window and write one PNG for each game update. `--keys` plays side 0 and `--start` skips the first pictures, both as in the row below. The match runs on a fixed clock, so the same options give the same frames. After a story battle this mode goes on to the result pages, where the same match in the window goes back to the start screen. Test 102 used it to compare the hand with the game |
| `--menu --out DIR --frames N [--keys N:BUTTON,...] [--start N] [--seed N]` | the menus without a window: one PNG for each game update, `DIR/frame_NNNNN.png`, N updates in all (`--frames` is needed). `--keys` presses a button on update N and lets it go on the next: `start`, `circle`, `cross`, `triangle`, `up`, `down`, `left` or `right`, for example `--keys 120:start,200:circle`. A match also takes `square`, `l` and `r`. `--start N` writes no pictures before update N. It prints each sound and each voice with its update, and writes no `audio.wav`. It runs on through a match and its result pages. The same options give the same frames and voices each run |
| `--menu` (or no option at all) | the game's title, main menu and story list, and the start screen, in the window (run with no option at all, an error stays on screen until Enter, for a double-clicked program). The title (`menu::Title`, prints `title`) and the main menu (`menu::MainMenu`, prints `main menu`) are the game's pages, drawn from its sprite files and tables ([menus.md](menus.md); test 74): on the title Enter is START, ↑/↓ choose, Z is ○ and Esc ends the program; はじめから plays `--battle 0:0`, つづきから and データインストール open the main menu (port-only: no saves). Left alone for about 60 s, the title fades to the logo page (`menu::Logo`, prints `logo`; Enter or Z goes to the next logo), and then starts again with its movie. On the main menu ←/→ choose, Z is ○, V is ✕ and Esc ends the program: シングルモード opens, its ストーリーモード opens the story list (`menu::StoryMenu`, prints `story list`; test 75) and フリー対戦モード goes to the start screen (port-only), the other items are refused (`not in the engine yet`), ✕ asks the game's dialog タイトルに戻ります…, and はい goes back to the title. On the story list ←/→ choose over the open stories (a new game's two, the tutorial and ひたぎクラブ; a chapter's first win of its battle 3 opens the next; kept in memory for the session with the battles' ranks and the doughnuts, as the engine has no saves; [menus.md](menus.md#the-story-list-page-13)), Z is ○, V is ✕ (back to the main menu), X or C is △ (refused) and Esc ends the program: ○ asks "…を開始します。よろしいですか？", and はい plays the story's first battle (`--battle n:0`). Once a story's match is over, Z opens the game's result pages (`result::Page`, prints `result page: …`; Z goes on; test 102; [menus.md](menus.md#after-a-story-battle)), and then the list of what next (`After`, prints `after battle: won` or `lost`, then the choice, e.g. `after battle: Battle(1, 1)`; test 77): 次へ or 再戦する plays the story's next battle or the same again, the last two rows ask first and go to the story list or the main menu; V is ✕: on the first two rows it opens the list again on row 0, on the last two it asks as ○ does; before the next sequence it fades to black over 6 updates; Esc ends the program. After a win in the tutorial or in a chapter's battle 3 (its last), no list shows: after the last result page the window fades to black over 6 updates and opens the main menu, as the game does (seen after chapter 1's battle 3 in test 93; read from the code for the tutorial; [menus.md](menus.md#after-a-story-battle)). Esc during a story's match goes back to the story list on that story (port-only). Movies play full screen with their sound where the game's code plays them ([menus.md](menus.md#story-movies); prints `movie A,B,C: IDnnnnn`): the title's before the title page (also on ✕ back from the main menu), a story battle's before its match (from the story list, はじめから and the list after a battle), and after a won story match, on Z, the battle's after-movie and then, after a chapter's last battle, the chapter's end, before the result pages. Enter (START) skips a story movie at once and ends the title's movie with a fade to white (below); Esc ends the program; a movie's sound takes the BGM's stream, as the game's code has it, and skipping stops only that stream. The main menu and the story list draw the button bar. The navigator's voices play as in the game (prints `voice 0x..: IDnnnnn`; [menus.md](menus.md#navigator-voices)). The yes/no dialog (`menu::Dialog`, prints `dialog`, then `dialog: yes` or `dialog: no`; test 76): ↑/↓ choose, Z is ○, V is ✕, Esc ends the program; it starts on いいえ. Like the game's dialog, it first shows nothing: for the press's update and one more for every 3 characters of its texts (`menu::dialog_shows`, fitted to the game's counts in test 93); then it opens with tone 3. The title, the main menu and the story list fade out over 6 updates before the next screen opens, and the main menu and the story list fade in from black over 6 updates when they open (`Fade` in `main.rs`; the game's fades seen in test 93). The title's fades are white: its movie fades in from white as it starts, and Enter on the movie does nothing until that fade is over; after it, Enter fades the movie to white, 4 white frames show as in the game (test 93), and the page comes in from white; a choice on the page fades to white. A story battle's movie and the start screen do not fade in. While a screen fades out, every key but Esc is dropped. The pages step 30 times a second, as the game's menus run (read). Every key press and release waits 2/30 s before delivery at the start of a redraw, but not while a movie plays (`FUN_0001efb4`, `FUN_00045b28`, read), and a held arrow repeats on 30 Hz frames 6, 9, 12… after delivery (tests 84, 89; [menus.md](menus.md#in-the-engine)). The main menu and the story list play BGM entry 1, and a match's end entry 0x1A after a win or 0x1B after a loss ([audio-format.md](audio-format.md#in-the-engine)). The start screen: the story's 21 battles and the 4 other battles (setups of mode 0 left out), labelled with the chapter, the battle and the two characters' names in the game's font, over the chosen battle's stage. ↑/↓ choose (the chosen one shows in 【】; the font has no arrow), Z or Enter plays it as `--battle --window` does, Esc ends the program. After a match it comes back (it prints `start screen`). The labels and this screen are the engine's own (port-only): it stands in for the game's character select, not yet decoded |

A second test hook: with the environment variable `KAMIMASHITA_STATUS` set to a file, the program appends
`first frame` to it when the window first draws, and `error: …` when it stops on an error after a start with no
options. `tools/scripts/start_test.py` reads it to start the program as a double-click does
([testing.md](testing.md), test 47).

## Structure

- `src/disc.rs`: reads the game from the ISO: the ISO 9660 directories, the CPK's `@UTF` tables (TOC, ITOC,
  GTOC; for `exrom.cpk`, which has no TOC, the ITOC's `DataL` / `DataH` sizes) and CRILAYLA
  ([file-system.md](file-system.md)); `src/names.rs` matches the files' names from the EBOOT's
  ID arrays as `tools/scripts/name_map.py` does. `Data` keeps each file it has read, decompressed.
- `src/eboot.rs`: decrypts the ISO's EBOOT in memory. It refuses a file that is not a PSP program file, one with another
  tag (the header's number for the keys it needs), one cut short and one with a damaged header
  ([release.md](release.md#the-eboot)).
- `src/formats.rs`: readers for `#AMB`, `#AMO` (nodes, meshes, skin), `#AMT`, `#AMM`, `#AMC`, `#BSK`, the
  stage and database tables (`scene_table` takes each row's scene for a stage; `placement_matrix` places a stage part,
  in the world or attached to the camera; `StagePart::frame` gives its motion's frame), and the EBOOT's file registry.
  It follows the Python reference decoders in `tools/scripts` and the format docs. It also does posing and CPU
  skinning (`Model::pose`).
- `src/scene.rs`: the scene interpreter. Each frame it runs the commands that start on it, like the game's executor
  (side 0's list, and side 1's listener scene in `Player::listener`), then advances the running interpolations (the
  "dur" arguments). It keeps each character's world matrix, visibility and motion, the camera (a shot of a camera
  file, or the orbit camera), the stage preset, class B's mash meter (`Sprite::meter`), and the random-motion tasks (a
  `random_motion_<chr>.bin` row's motions and `CHR_RND.amc` shots, and the target lock that eases the camera target to
  the `_EYE` node by 1/16 a frame; `Player::aim`). It queues the bone cameras and the particle effects (`BoneCam`,
  `Particles`), which `Scene::on_bones` in `main.rs` places on the characters' bones. `scene::finished` gives the
  update a battle scene is finished on. See below for which commands it runs.
- `src/particle.rs`: the particle effects (`.ame`, [particles.md](particles.md)): `Effect::new` reads a file,
  `Effect::update` runs one update and `Effect::draws` gives the triangles. They are drawn after the characters and
  before the sprite layers.
- `src/sprite.rs`: scene sprites (`#AMA`, [sprite-format.md](sprite-format.md)): samples an animation at a time
  and turns its node tree into screen quads, like the game's `FUN_000f5c28`. `tools/scripts/ama_dump.py` is its
  Python reference; `Ama::node_alpha` gives a node's alpha (a dialog's texts fade with it). `Scene::sprites` in
  `main.rs` loads a sprite's `.ama` and `.amt` (through ID08246) the first time it shows.
- `src/result.rs`: the result pages after a story match ([menus.md](menus.md#after-a-story-battle)): the match's
  numbers, awards and rank, and the steps of pages 0xF, 0x10 and 0x12. `After` in `main.rs` runs and draws them.
- `src/hud.rs`: the battle screen ([battle-screen.md](battle-screen.md)): which animations and frames of the HUD's
  sprite files (ID13707 bar, ID13713 gauges, ID13711 hand, the bar-tip icon by side 0's character) show the bar,
  the gauges and side 0's hand, as the game's widgets set them (`FUN_0006f2e4`, `FUN_00073d4c`, `FUN_0006eccc`).
  `Hud` in `main.rs` loads the files the first time they show and draws them at priority 13 over the scene; the
  bar-tip icon sits on the root node of its anim 0 (`Ama::root_pos` in `sprite.rs`, like `FUN_0006b9a0`).
  `hud::Shown` eases the bar and gauges, shakes the bar (`Shown::shaking`) and tracks the rest: the bar-tip icon's state
  (`hud::icon_anims`; set around a scene by `Shown::coming`, `Shown::line_over` and `Shown::turn_over`), what the middle
  of side 0's full ring shows (`hud::Middle`, set by `Shown::choosing`), the gauges' threshold anims 6–9, 割込
  (`Shown::cut_at`), side 1's held type icon (`Fx::held`, dropped by `Shown::no_card`), a combo's end
  (`Shown::end_combo`) and the used-up marks (`Fx::used`, started by `Shown::mark` and played again by `Shown::set` at a
  round's start, test 98). It also lists the battle screen's tones (`Shown::tones`). `hud::subtitle_page` picks the
  subtitle's page (turning when scene frame + 2 passes the page time, and returning nothing before
  `hud::subtitle_shows`, a shortcut; tests 94 and 99). The round title (ID13709), the round card at a round's end
  (ID13733) and the matchup banner come from `View::round`, `View::ended` and `View::banner` (`Banner::combo` adds the
  combo count). `hud::lead_in` says how many updates before its scene a card's first parts show. `hud::Prompt` holds
  side 0's button prompt (ID13659) during a scene, what was pressed and when, and judges keys; `View::prompt` draws it,
  `Prompt::sounds` lists its `es_s_btl` tones and `Prompt::race_over` says when a race's result has shown;
  `View::carried` keeps the last scene's prompt, whose hit and 成功 / 失敗 play on into the next scene. `hud::SUBTITLE`
  marks where the subtitle goes among the sprites. `Hud::draws` lays out a non-empty subtitle's rows left-aligned in a
  block centred on x 240, size + 2 + 8 · size / 24 (28.7) pixels apart (test 92). `Hud::text` draws each row at size 20,
  scaled 20 / 24 of the font's pixels (`FUN_00037264`; the 24 is read from the font's header, `pgf::Font::scale_box`),
  from a texture made once per text.
  `hud::CARD_TEXT` marks the front card's text: a column whose top is 100 pixels above node 3 of ID13711 anim 0, or
  above node 1 during the hand's decide (below). `Ama::node_pos` finds node N as the node whose first segment has
  id N, like `FUN_0002b9a4`. The text is drawn at `CARD_TEXT_SIZE` 13 in
  `main.rs`, scaled by 13 / 20, the font's column width from its header (0.65, as test 32 fitted;
  [font-format.md](font-format.md)). A hand card's text is set in one column (`hud::card_column`:
  line breaks dropped, and from 14 characters the first 13 + "…"; read from the code, the 13-character cut checked
  live in test 92, [font-format.md](font-format.md#vertical-text)). During side 0's card scene, up to scene frame
  26, `hud::items` draws the hand's decide, its animation after a pick: anim 0 from frame 124, the 決 emblem
  (anim 62), and the card's type icon and text, with the text and the emblem on node 1. From frame 27 it draws the
  close (anim 0 frames 241–253) with the text on node 3. From scene frame 40 it draws no hand (a shortcut: the game
  holds the close's end frame, 255, with the cards off screen). It draws the decide for a plain card and for a combo's
  starter, not for a combo's next line or a cut-in. While a combo goes on, the next card's text waits on node 0x21 of
  the hand (anim 9). `hud::anchors` asks for ID13711 whenever side 0's banner shows. The card's text is the
  played line's: `--out` hands `Hud::draws` the line's text, and the window does so once side 0 is not choosing
  ([battle-screen.md](battle-screen.md#hand-cards-id13711), test 94).
  `hud::Hand` holds side 0's hand while it chooses: the cards' types, the front slot, the hand's last turn (← / →: the
  old front slot, the direction and how many frames ago it started), the frames since the hand opened, each card's mark
  (`hud::mark`) and the decide's short form after △ or an empty slot (`Hand::short`). From it `hud::items` draws the
  arrows (anims 6 and 7) and the time bar (anim 2 at frame 100 − left × 100 / 150), all three on anim 1's node 6, with
  the bar under the arrows. On a turn it draws anim 0 frames 31–34 or 41–44 and the arrow's frames 10–13; the old front
  card's icon fades out on frames 20–23, the new one's then fades in on frames 0–4, and the idle loop restarts on frame
  10. During a turn it draws two `CARD_TEXT` items: anim 0 is the new front card's text, on node 2 (→) or 4 (←), and
  anim 1 the old one's, on node 3. Each item's frame is the text's opacity: (u + 1) × 32 / 255 for the new text after u
  whole updates of the turn, and the rest for the old (`FUN_0007577c`, `FUN_00075444`; unit test `hand_turn`). The
  window's `Live::frame` plays the front card once `hud::TIME_LIMIT` (150 updates at 30 per second) has passed since the
  hand opened, when the hand is not turning, and only once per side 0's turn. `Live::key` drops every key but C (△)
  while `Live::turning` is set (the 4 updates after ←/→).
- `src/menu.rs`: the game's menu pages ([menus.md](menus.md)): `menu::Play` and `menu::Anim` play a page's
  animations as `FUN_00093750` / `FUN_000934b0` do, `menu::table` reads a page's animation table from the EBOOT
  (`FUN_0009fa94`), `menu::Title` is the title page (page 1), `menu::Logo` the logo page (page 0),
  `menu::MainMenu` the main menu (page 2, its items and
  シングルモード's column), `menu::StoryMenu` the story list (page 13), `menu::Dialog` the dialog box (page 22:
  yes/no, or the list of 4 rows after a story battle; mode 5 rows play as `menu::Play::Unseen`, not drawn) and
  `menu::bar_layout` the button bar's layout; `menu::words` reads a table of words from the EBOOT; `menu::Progress`
  holds the stories opened and marked new, each battle's rank and the doughnuts (in memory only); `menu::dialog_shows`
  gives how many updates a dialog draws nothing before it opens (1, plus one for every 3 characters of its texts; fitted
  to test 93's counts), and `menu::voice_entries` and `menu::navigator` pick the navigator's voices.
  `Fade` in `main.rs` draws the whole-screen fades between the menus over 6 updates, as the game's `FUN_00097270`
  (out) and `FUN_0009724c` (in) do: white on the title, black elsewhere.
  A played-once animation with no end frame ends once past `Ama::len` in `sprite.rs` (`FUN_00093b08`). `TitleScreen`,
  `LogoScreen`, `MainScreen`, `StoryScreen`, `After`, `dialog_draws` and `bar_draws` in `main.rs` draw them in the
  window, and `window::write` to PNG files (a match too); `text_block` places the centred texts by the code's rule
  (`FUN_00021628`, [font-format.md](font-format.md#drawing)). Unit tests play the pages' and the dialog's flows and
  the bar's layout, and `decide_after_battle` in `main.rs` the list's choice after a story battle.
- `src/pgf.rs`: the PSP PGF font ([font-format.md](font-format.md)): reads `rom/font/ESC_HGPMB.pgf` (outside the
  CPKs, in the disc's file system), decodes a glyph's run-length bitmap and metrics, and lays out one horizontal
  line (`Font::line`) or one vertical column (`Font::column`, with the turns and shifts of `vertical_form`) in white;
  `Font::advance` sums a line's advances. `Hud::text` in `main.rs` draws the black outline on screen where its
  `outline` argument asks for it: the text in black one screen pixel left, right, up and down, under the white text, as
  the game's code does. The subtitle, the award lines on the result page and the engine's own screens have it. The
  hand's card texts (since test 102) and the game's menus do not ([font-format.md](font-format.md#drawing)).
- `src/render.rs` and `src/shader.wgsl`: draw world-space triangles with texture, vertex colour, alpha test,
  blending (alpha, or additive for blend function `0xA2`: the stages' sunbeams, see
  [lighting.md](lighting.md#stage-sunlight-additive-parts)) and linear fog, using the material flags, plus the
  characters' shade-map pass. Materials with flag bit 1 drop the faces that wind clockwise on screen, and the alpha
  test passes every alpha above 0 ([model-format.md](model-format.md#material-list-and-materials)). Sprites are drawn
  in screen space with their textures clamped or repeated as each key's clamp word says (0 repeats, 2026-12-10) and
  their flash (the GE fog colour): priorities below 4 (layers −2, −1) before the stage and characters, the others
  after them, in order of priority. Output goes to an offscreen target or a window.
  - A triangle with a corner outside the GE's drawing range is left out, as on a PSP. One difference is known: when the
    near plane cuts off one corner of a triangle, the engine can leave out a part that a PSP draws
    ([stage-format.md](stage-format.md#layouts-stage_stageamb-40-entries); tests 100 and 103).
  - Port-only: in a picture taller than the PSP's 272 rows, a sprite's texture is read no closer than half a PSP pixel
    to the edges of its quad (`inside` in `render.rs`). Without this, the BANPRESTO and Dimps logos had a thin grey line
    along two edges, and the main menu's skyline had one at its top.
- **Character lighting** ([lighting.md](lighting.md)) has three parts: the stage's ambient colour on lit materials (on
  the CPU, in `main.rs`); a second pass with the stage's shade map, like the game's two-pass character draw; and the
  hair shadows, drawn with the stencil buffer.
- `src/battle.rs`: the battle rules (type factor, bar, gauge, winning), the game's random numbers, hands and
  draws, the CPU's choice, specials, combos, and the setup, deck and AI tables. The CPU starts combos, interrupts side
  0's cards and first combo lines with a special or a cut-in card (`battle::interrupt`; test 56), answers side 0's
  missed special press with its special (the same decision, called from `main.rs`; test 98), and lands presses,
  sequences and counters with its AI record's odds. Side 0's choices come from `battle::Me`: `--picks` first,
  then the engine's own rule (`battle::Auto`, port-only): a special whenever one can start (`Battle::can_special`:
  a full gauge, none started in the match), else the first card that can start a combo, else the card with the
  best type factor (the lowest slot on a tie); in `--window`, the keys. `battle::Me::landed` says whether side 0
  landed a timed press or sequence (`battle::Input`): `Auto` lands them all; in `--window` the keys decide.
  `battle::presses` reads each character's three timed presses (ID14307) and `battle::Press` holds the game's
  window rule, on the scene's clock (its frame is the table's − 1, test 55). `Battle::replies` says whether the
  defender's reply follows: a push of 300 or more that did not end the round (`FUN_0003a7e0`, tests 55, 66, 67).
  `battle::reply_line` is the reply (line 53 for KYM, 44 for every other character, `FUN_0004bd6c`), and
  `battle::lost_line` the loser's line at a round's end. `battle::gap` gives the wait between two scenes
  ([A match's timing](#a-matchs-timing)).
  A CPU's counter plays its counter line (`battle::counter_line`,
  `FUN_0004b85c`), then the 12-press race (`battle::Input::Race`, `battle::race_won`; `Input::race_intro` and
  `Input::race_end` put it on the scene's clock, from 2 updates after the line is finished), then side 0's line for
  the outcome (`battle::race_line`, `FUN_00036abc` / `FUN_00036b3c`; test 71): the CPU presses with its AI odds +4 each
  frame;
  `Auto` presses every 3rd frame (`battle::AUTO_RACE`, port-only), in `--window` the keys. A combo stops at a win.
  Bonus rules apply to the push, the gain and the defender's loss (`Battle::bonus`, with each side's history and rule
  table; rule 9 is not modelled, as no line file uses rules 7–9); the gauge percent is not (100 in every line file).
  The defender's gauge loses line +0x18 × the type factor (KYM's line 214 gives it 30 × factor; test 62).
  `battle::strength` is a line's strength against a character, int(strength × against% / 100) (`FUN_0004d150`);
  `battle::Card::tone` picks the `es_s_btl` tone a hand card plays when chosen (`FUN_0003f5e8`: 15 for a strength of
  300 or more, else 2 / 19 / 1 by its type matchup; the strength before the type factor, test 61). Unit tests replay
  the 20 cards of the traced battle (every bar and gauge value), its two specials, the live combo, TUB's traced hands,
  the AI record pick, side 0's own rule, the hand cards' tones and `--picks` parsing, the press windows, the reply
  rule, the CPU's interrupts, the cut cards' pushes, line +0x18's gauge drain, the bonus rules, the race's winner and
  the counter's and race's lines.
- `src/audio.rs`: decoders for ADX streams and the sound-effect banks (`.phd` + PS-ADPCM `.pbd`), the mixer and
  the WAV writer ([audio-format.md](audio-format.md)). `battle::bgm` picks a battle's BGM. `audio::Voice` plays one
  sound, resampled linearly, at its level (`Pcm::gain`, [Levels](audio-format.md#levels)) and looped at its loop
  start; `audio::mix` (the WAV) and `audio::Output` (the window's
  sound device, through the `cpal` crate, f32 samples at the device's rate) both use it. `audio::Tap` keeps what
  `Output` hands the device, for `--sound-tap`. `Output::play_tagged` starts a sound that `Output::stop_tagged`
  cuts off (the hand's tone 3, stopped on the pick) and `Output::fade_tagged` fades out over 30 updates (the BGM at a
  round's end; `mix` takes the same fades). `audio::adx_frames` is an ADX file's length in scene frames.
- `src/movie.rs`: the movies (`.pmf`, [formats.md](formats.md#file-types)): `movie::video` takes the H.264 stream
  out of the PSMF's program stream (the payloads of its 0xE0 packets), and `movie::Movie` decodes it one frame at a
  time to RGBA with OpenH264 (`frame`; `up_to` catches up to the frame due, at 30000/1001 frames a second).
  `movie::length` is a movie's length from the PSMF header. A unit test demuxes a small made-up PSMF.
  `Registry::movie` in `src/formats.rs` reads the movie tables (0x151FB0 and 0x1521F0, module addresses).
- `src/main.rs`: command line, loading (stage, characters, the motion and camera tables), and the frame loop. On each
  frame `Scene::stage_parts` builds the layout's shown parts again, with their motions (`Scene::part_motion`), the
  stage's yaw and the texture scroll. They are drawn in file order, the transparent meshes last, farthest first. Its
  `window` module plays in the window: a free scene, a match (`window::start` runs the battle in its own thread; side
  0's choices and presses come from the keys through `Remote`), the game's title, logo page, main menu and story list
  (`TitleScreen`, `LogoScreen`, `MainScreen`, `StoryScreen`), the result pages and the list after a story battle
  (`After`), or the start screen (`Menu`, port-only), which comes back after a match not started from the story list.
  `App::queue` lines up the movies before what comes next and `Playing` plays one (`render_movie` is `--movie`). One
  sound stream, `BGM`, plays the battle's BGM, the menus', a match's end music and a movie's sound, one at a time
  (`App::play_music`); another, `VOICE`, plays the navigator's voices (`App::voice`). Non-repeat key events wait 2/30 s
  in `App::keys` before `App::deliver` hands them on at the start of a redraw; losing focus clears the queue, and an Esc
  that closes the window stops the redraw immediately. A held arrow repeats in the menus counting from delivery
  (`App::arrow`). Leaving a match ends its thread at its next wait and stops its sounds (`audio::Output::stop`).

**Damaged files.** A few limits, all port-only, keep a damaged file from filling the memory or running without end. The
game's own files stay below them (counted in the files, test 99):

- The engine refuses a read past the ISO's end before it reserves any memory for it (`Iso::read`; unit test
  `a_read_past_the_end_reserves_nothing`). With only the first 1 MB or 50 MB of the ISO, the engine stops at start with
  the message "the ISO is damaged or incomplete; dump the disc again" (2026-12-25).
- A scene lasts at most 18,000 frames, 10 minutes (`LONGEST` in `scene.rs`). The longest voice or music file lasts
  10,138 frames.
- A window that was not drawn for a long time, for example while the PC slept, skips most of the frames it missed once
  the scene is 3,000 frames past its `END` (`Scene::advance_to`). By then only repeating motions are left. A damaged
  scene whose frames each take longer than 1/30 s to run can still make the window stop responding. A held pose
  ([motion-format.md](motion-format.md#the-pose-a-scene-starts-with)) can add to that: if it was in the middle of a
  fade, the engine repeats the fade's steps, up to 60, on every frame of the next scene.
- A fade between two motions lasts at most 60 frames. The files' longest is 45.
- A scene runs at most 16 at once of each of these: random motions, bone cameras, particle effects, sprites, and
  sounds not yet played (`scene::MANY`). A command past the limit does nothing. No scene in the files has more than 10
  commands of one of these kinds (MYO scene 55: 9 sound effects and a voice). The same limit holds for the volumes of a
  character's hair shadow ([lighting.md](lighting.md#hair-shadows)); the files have at most 14 (test 100).
- At most 64 sounds play at once (`audio::VOICES`). One more ends the oldest. In the window, the BGM, the navigator's
  voice and the hand's tone 3 are never the ones that end.
- In one `#AMB`, the entries' sizes may not add up to more than the file's size, nor the pixels' sizes in one `#AMT`.
  One `#AMM` or `#AMC` may not have more keys than the file has bytes, one `#BSK` not more events or face keys, and one
  `#AMO` not more vertices, skin entries, skin groups or slots (`formats::count`). The engine stops with an error at
  such a file. All 5,072 files of these kinds in the game pass, those inside other files included (test 99).
- The drawing of one `.ama` animation stops after 512 nodes and segments (`STEPS` in `sprite.rs`). The files need at
  most 90 nodes, and 8 segments in their first 400 frames.
- The particles' limits are in [particles.md](particles.md#in-the-engine).

`cargo test --release` passes 96 unit tests and leaves out 1 (`disc_matches_extraction`, which needs the game's files;
2026-12-25).

### Scene commands

Implemented, with the semantics in [scene-opcodes.md](scene-opcodes.md):

| Kind | Opcodes |
|---|---|
| motions | `MOTION_PLAY` 04, `MOTION_PLAY_EX` 1D, `MOTION_PLAY_TABLE` 3C (index → file: [motion-format.md](motion-format.md#which-motion-a-scene-plays)), `RANDOM_MOTION` 39 (face, motions, shots and preset: [scene-opcodes.md](scene-opcodes.md#random_motion-0x39)) |
| placement | `CHAR_SET_POS_EX` 1E, `CHAR_SET_ROT_EX` 1F, `CHAR_ROTATE_EX` 20, `SET_FORMATION` 32, `CHAR_VISIBLE` 1A |
| faces | `FACE_SET` 16, `FACE_SET_TABLE` 3D (a pattern by character), the motions' face keys, lip-sync from `VOICE_START` 0F ([model-format.md](model-format.md#swappable-parts-faces-and-hands)), and `LOOK_AT` 30, modes 0 and 2 ([the pupils](model-format.md#the-pupils-look_at)) |
| colour | `CHAR_TINT` 31: the character in one flat colour |
| camera | `CAMERA_EYE_REL` 21, `CAMERA_TARGET_REL` 24, `CAMERA_EYE_BONE` 22, `CAMERA_TARGET_BONE` 25, `CAMERA_FOV2` 27, `CAMERA_YAW_EX` 2A, `CAMERA_ANIM` 28, `CAMERA_ANIM_CHAR` 42 (a shot by character) |
| stage | `SCENE_PRESET` 2E (layout, clear colour, fog, preset camera), `STAGE_PARTS_VISIBLE` 1B, `STAGE_ROT_Y` 3B (only with a1 > 0, as the one scene that uses it) |
| particles | `PARTICLE_PLAY_REL` 2C, `PARTICLE_ATTACH` 2D: with duration, mirror, bone, follow and mash scale ([particles.md](particles.md#in-the-engine)) |
| sprites | `SPRITE_SHOW` 36, `SPRITE_SHOW_B` 37, `SPRITE_SHOW_CHAR` 3E, `SPRITE_SHOW_B_CHAR` 3F, `SPRITE_SHOW_STAGE` 40, `SPRITE_SHOW_B_STAGE` 41: the sprite and the `CMN/bg` background, class A held, class B played (or a mash meter with a6, `scene::Sprite::meter`), at the layer's draw priority ([sprite-format.md](sprite-format.md#the-command)) |
| movies | `MOVIE_START` 3A (side 0, when the talk line has a movie: hides both characters and the stage until the next scene, a preset change or 1B, and plays the movie full screen at the movie player's priority 11, over the stage and characters and under the HUD), `MOVIE_STOP` 43; the movie also stops at its end and when its scene ends ([scene-opcodes.md](scene-opcodes.md#sound)) |
| flow | `END` 01 (scene length; in a battle, with the voice and the movie, when the scene is finished: `scene::finished`) |

Target selectors, own/other-character frames, role-1 alternates and the role-1 mirror (FUN_0002f650: x negated
in the frame's ground-plane space) follow the game's helper functions.

Motions cross-fade over the blend argument like the game ([motion-format.md](motion-format.md#cross-fades)). Each
model node takes the motion node whose name matches (`formats::names_match`, the game's `FUN_000e56fc`; before
2026-12-10 the engine matched them by index, which differs in 1,150 of the 3,094 model and motion pairs, for example
KYM's arms in the motions without its `_EYE` and `_THIN` nodes). After a camera shot the orbit camera keeps the
shot's roll and FOV (camera +0x7C / +0x80, `FUN_0000b744`; [camera-format.md](camera-format.md)). The camera roll
turns the up vector by −roll about the view direction (`Scene::view_proj`, confirmed against a rolled game frame in
test 90). Before test 90, it turned by +roll and tilted the image the opposite way. `#AMT` textures are unswizzled
when entry flags (+0x04) bit 31 is set (`formats::textures`, `FUN_000e9544`, test 90). This covers all 1,242 textures,
including the three direct-colour ones ([model-format.md](model-format.md)).

Sound: `VOICE_START` 0F, the listener's reply `VOICE_START_TABLE` 44 and `SE_PLAY` 0D (see [Sound](#sound)).

Since test 100 the engine runs every command that a scene uses. It skips `VOICE_STOP`, `SE_STOP`, `PARTICLE_PLAY` 11 and
every other command that has 0 uses in [scene-opcodes.md](scene-opcodes.md#opcode-table) and is not in the table above.

A scene's start follows the game's ([scene-opcodes.md](scene-opcodes.md#how-scenes-run)): both characters in their
slots, preset 0's stage, and the last pose of a character that gets no motion.

## A match's timing

Both `--battle … --out` and `--battle … --window` follow the game's own times (since test 99, 2026-12-21). What is
known about them in the game: [battle-flow.md](battle-flow.md#the-round) and
[scene-opcodes.md](scene-opcodes.md#how-scenes-run).

**When a scene is finished** (`scene::finished`). Without a voice, or with `END`'s a0 below 0, it is the update after
`END`. With a voice it is 2 updates after the voice's end, rounded up, plus a0 − 1 more when a0 is above 1; `END`'s
start frame then plays no part. When the listener replies too (`VOICE_START_TABLE`, 12 commands), the later of the two
ends counts. In both cases a movie must be over first, counted in the same way.

**The wait after it** (`battle::gap`), in updates to the next scene's frame 0. Until then the old scene goes on. Past
its `END` no more of its commands run, but its motions, camera and sprites keep moving, as in the game
([scene-opcodes.md](scene-opcodes.md#how-scenes-run)). The numbers were logged in the game on every update
(tests 96–99), unless the table says otherwise:

| Next scene | Updates |
|---|---:|
| the same turn's next line: a press (also the next one after a race), line 3 or 4, a counter line, a combo's next line | 3 |
| the defender's reply | 4 |
| a special decided before the turn: any CPU's, or side 0's after a race | 6 (logged twice, both after a race) |
| side 1's card after its own reply | 8 (it already chose its card while the reply played) |
| the next turn's card or combo | 11 |
| side 0's special in its own turn | 9 |
| the loser's line at a round's end | 17 (logged 5 times with 17 and 4 times with 18) |

There is no wait after a scene that an interrupt cuts, or that ends with a press decided by a key. A counter's race
starts 2 updates after the counter line is finished (tests 97 and 98). The line for its outcome starts 46 updates after
the race is decided: the result shows for 45, and the line follows 1 update later (`Prompt::race_over` in `hud.rs`).

**A round's start.** The round title shows for 29 updates and 開始 for 31. Before the title the stage's clear colour
shows alone for 2 updates, and after 開始 for 1 (`hud::flat`; tests 96 and 98). The battle screen is hidden from the
title on and comes back on the start line's frame 2, with the used-up marks (tests 98 and 99). Round 1 starts the same
way (test 102). A shortcut: before round 1's title the engine shows the clear colour too, where the game shows white for
at least 1 update.

**A round's end** (tests 96, 98 and 99):

- The loser says its line: 18, 19 or 20 while the match goes on, 12, 13 or 14 when it is lost, and always 46 for KAB
  (KAN's model 29) (`battle::lost_line`; `FUN_0004c4dc`, `FUN_0004c364`, read). Its random number comes from a copy of
  the random state, so the choices of a seed stay the same.
- The BGM fades out over 30 updates from the line's first frame.
- The battle screen shows up to frame 48. From frame 49 the round card (ID13733) shows alone.
- The next round comes after 91 updates, or, when the line lasts longer, 2 updates after it is finished
  (`hud::ROUND_END`). The 91 are read from the code, for a match with no replay recorded. Every capture has the game's
  replay offer, which the engine does not have. After a longer line the game waits about 4 updates more (read).
- The last round's line and card play too. `--out` without `--window` ends there. The window then shows the engine's own
  result (port-only) and, after a story battle, the result pages ([menus.md](menus.md#after-a-story-battle)).

**Checked** (test 99, 2026-12-21): 12 lines of `--battle 0:0 --seed 4 --out` also stand in a log of the game, with the
same scene and voice. For 10 of them the scene is finished on the same update. For KYM's line 55 and TUB's line 55
the game was 1 update later. The printed choices of 8 seeded matches did not change with the new timing.

## Sound

With `--out` the engine writes `audio.wav` (44,100 Hz, stereo, 16-bit) beside the frames
([audio-format.md](audio-format.md#in-the-engine)):

- the talk line's voice (`--line`, or each line of `--battle`) from the frame of `VOICE_START`, also when the
  command turns lip-sync off;
- `SE_PLAY` tones from `es_s_btl` or the command side's `es_s_<chr>`;
- with `--battle`, side 0's button prompt tones from `es_s_btl`, as its presses and sequences land or miss
  (`hud::Prompt::sounds`; [battle-screen.md](battle-screen.md), test 42);
- with `--battle`, the battle screen's own tones from `es_s_btl`: a card's bar push, the gauges rising, falling
  and filling, the round title, 23 at a combo line with a next line queued, 割込's 0x1A on frame 46 of a cut card
  (`hud::Shown`, `Shown::cut_at`; tests 53, 55, 57 and 85). In the
  window also the hand's: tone 3 while side 0 chooses, cut off on the pick; tone 0 on each cursor move; the chosen
  card's (`battle::Card::tone`), or 23 for a combo; none for △, as in the game (tests 54 and 55,
  [audio-format.md](audio-format.md#how-the-game-plays-sound)). A pick on an empty slot plays tone 0, as the game's
  `FUN_0003f5e8` does (read from the code);
- the tones of the stage parts' animations
  ([stage-format.md](stage-format.md#part-list-stage_stagebin-32-bytes-per-part));
- with `--battle`, the battle's BGM, looped (other modes than 2 give none). It fades out over 30 updates from the
  loser's line's first frame and starts again on frame 3 of the next round's start line. Since test 102 round 1's
  BGM also starts on that frame.

In the window (`--menu`) the main menu and the story list play BGM entry 1, a match's end entry 0x1A after a win or
0x1B after a loss, and a movie its sound, each on the BGM stream, which a new track stops at once (read from the
code; [audio-format.md](audio-format.md#in-the-engine)). Skipping a movie stops only that stream. The navigator's
voices play on a stream of their own ([menus.md](menus.md#navigator-voices)).

Sounds are placed at 30 frames per second and resampled linearly. Each plays at the game's level measured in
test 48 (`Pcm::gain`: mono ADX 1/√2 a side, stereo ADX 1.0, a tone its word 8 / 8192;
[audio-format.md](audio-format.md#levels)), centred, with the volume options at their default. Loud passages still
clip (`--battle 0:0 --seed 1 --out --frames 5960`: 74 of 198 seconds, 110 at full volume). There is no stage
ambience.

`--window` plays the same sounds on the default sound device (`audio::Output`: f32 samples at the device's rate,
volume 0 with `--background`). Each starts when the window draws its frame, so up to a frame late. With no such
device it prints `no sound: …` and plays none. Test 46 recorded what the device was handed through a whole match
(`--sound-tap`): no gaps, but clipping in 204 of 402 seconds, worst during the specials, with every sound then at
full volume ([testing.md](testing.md)).
How it sounds to a listener is not yet tested.

With `--out`, to join frames and sound:

```
ffmpeg -framerate 30 -i frame_%05d.png -i audio.wav …
```

(`frame_%04d.png` for a single scene.)

## Checked against the game

PPSSPP, tutorial, 2026-12-02, headless test copy (no window; see [testing.md](testing.md)).

**Still frame.** Saved with the CPU paused:

- the camera object: `TUB_EX.amc` shot 3, eye (0, 7.5, 12.63), target (0, 6, 3), FOV 35°;
- both characters' world matrices;
- the stage layout (21; the stage is `*(player + 0x48)`);
- RAM, and a screenshot.

Hanekawa's in-RAM skinned mesh matched `TUB_SCN_002.amm` at frame 2 to 5e-6. The engine's render of that state
shows the same view as the game: the same desks, floor, sunlight patches and the same framing of the character.
Fitting the FOV against the screenshot gives the file's value exactly, so the FOV is vertical.

**Scene 52 played by the interpreter.** That frame turned out to be frame 71 of Hanekawa's scene 52 (Hanekawa
side 0 with role 1, Araragi side 1 with role 0). The engine's playback of the scene was compared with the game at
scene frames 15, 35, 60, 71, 75, 120 and 185:

- **Motions:** at frame 15, Hanekawa's skinned mesh in RAM matched the file and frame the interpreter chose
  (index 36 → `TUB_KIH_03_SAD_001_2.amm` frame 16) to 4.5e-6. Both characters' motion frames matched at every
  checked frame, including a looping 41-frame motion (frame 13 after 136 frames) and a one-shot motion held on
  its last frame.
- **Placement:** world matrices equal (Hanekawa at the origin turned 180°, then 0°; Araragi at x = 23 turned −90°).
- **Camera shots** (frames 15, 35, 71, 75, 120): the pictures line up edge for edge. At frames 15 and 35 the
  game's eye and target equal the decoder's to 4 decimals.
- **Orbit camera** (frames 60 and 185, eye and target set relative to a character, moved over 20 frames): fitting
  the FOV against the screenshots with the interpreter's eye and target gives correlation 0.96 and 0.91 at the
  best FOV. That FOV was 10°, because the test ISO still had test 1's patch (every `CAMERA_FOV2` set to 10). The
  game's RAM showed `FOV2` = 10 in both commands. The test ISO was restored afterwards.

**Cross-fade** (2026-12-03): with the blend of the frame-70 `MOTION_PLAY_EX` set to 30 in RAM, Hanekawa's
skinned mesh in the game matched the engine to 6e-6 at every checked frame of the fade (71–99). Without the fade
it was up to 4.5 units off ([motion-format.md](motion-format.md#cross-fades)).

**Lip-sync:** with `--lip 4`, Hanekawa's mouth in scene 52 equals the game's at 92 of the 93 frames from 28 to 140
where she is drawn ([model-format.md](model-format.md#lip-sync)).

**Faces:** `FACE_SET(1, 13)` at frame 170 closes Hanekawa's eyes in a smile in both. The face nodes the engine
finds by name are the ones the game uses (char+0x38…0x48 in RAM).

**Random motions** (2026-12-03, [testing.md](testing.md) test 27): the category and row the game picked matched
the decoding in 14 of 14 calls. The engine's face point for KYM (the `_EYE` node), (−4.87, 15.06, −0.30), lies
among the game's eased camera targets (x −4.39 to −5.28, y 14.07 to 15.0, z −0.35 to 0.85).

**Sprites** (2026-12-03, [testing.md](testing.md) test 29): `--scene KYM:71` holds `KYM/w12_hentai` on its start
frame for frames 0–44 (0x36, 45 frames) and plays it from frame 45 (0x37), up to the pink 變 card. Its
Python reference, `ama_dump.py`, draws animation 0 like a game frame of that scene. In test 90, captured game frames
of KYM line 150 (KYM scene 71) matched `--line KYM:150` at frames 1–9, 16, 23 and 37, before HTG countered at frame
45. Test 100 compared the whole scene ([sprite-format.md](sprite-format.md#checked)).

**Subtitle** (2026-12-04, [testing.md](testing.md) test 31): in `--battle 0:0 --out`, frame 460, TUB line 461's text
lands within about a pixel of the game's subtitle in a captured frame, in the same typeface and glyph shapes. Its rows
(test 92), the round titles (tests 34, 85 and 91), both sides' matchup banners (tests 36 and 91) and the combo counter's
pieces (test 37) were also compared with game frames, and `hud::Shown`'s bar easing gives the game's values frame for
frame (test 35). The gauges' flashes match the game since test 102 ([battle-screen.md](battle-screen.md#gauges)). The
outline was compared by eye only (test 92, [font-format.md](font-format.md)). In test 92, the engine's two rows for KYM
line 150 land within a pixel of the game's in x and y, except that the second row ends 3 pixels further right (x 193
against the game's 190). The subtitle's page timing follows the game's page counter as read from memory in test 92 and
is covered by the unit test `subtitle_pages`; no engine frame of a page change was compared with a game frame. In test
94, KYM line 151's subtitle first showed on scene frame 5 both in the game's per-update captures and in `--battle 0:0
--seed 1 --out` (frames 4–6 compared).

**Card text** (2026-12-04, [testing.md](testing.md) test 32): the front card's text in test 30's shot 76, set by
`Font::column` at 0.65 of the font's pixels and placed 100 pixels above node 3 of ID13711 anim 0, spans y 55–222
as the game's and sits about 1 pixel right of it. Checked with a local patch to `--battle 0:0 --out`; the
`--window` mode draws it too; test 40's screenshots show it there, not compared with a game frame
([font-format.md](font-format.md#vertical-text)). In test 92, a 15-character card in the game showed 13 characters
and "…", and a full-width space stayed a gap, matching how the engine sets them. In test 94, the hand's decide and
close in `--battle 0:0 --seed 1 --out` (KYM line 151, frames 0–31) placed the card, its text column, its type icon
and the 決 emblem where the game's per-update captures show them. The characters of the text differed, because
the test had overwritten side 0's deck in the game ([battle-screen.md](battle-screen.md#hand-cards-id13711)).

**Stage** (test 99, 2026-12-20 and 2026-12-21; stage CLS). The culling, the alpha test and the eyes' place were
checked against the game's captures from tests 97 and 98. The table gives the mean difference from the game, of 255,
before and after these changes, over the pixels that they altered:

| Scene | Before | After |
|---|---:|---:|
| TUB 101 | 33.1 | 1.8 |
| TUB 102 | 41.1 | 2.3 |
| TUB 103 | 33.3 | 1.5 |
| KYM 111 | 23.3 | 3.1 |
| KYM 112 | 139.7 | 6.8 |

TUB scene 52 was compared with test 95's captures again, frames 0–119, right of the hand and below the HUD bar (x
60–480, y 60–230). The mean difference fell from 5.7 to 2.4, and the game's wall is no longer brighter: what is left
lies on edges, on the floor and under the matchup banner. TUB scene 53 was compared with test 99's captures of frames
30–100, right of the hand (y 100–170): the mean difference is 1.9.

**Scenes on seven stages** (test 100): 46 scenes were captured update by update in the game and compared. In the median
frame they differ by 1.2 to 6.0 levels of 255, and KYM 54, with its random streaks, by 8. The table is in
[testing.md](testing.md#scenes-compared-in-test-100).

**The camera over whole scenes** (test 99, runs h5 and h6): the engine's eye, target, roll and FOV match the ones logged
in the game to within 0.0008 on every update compared. Those are frames 0–239 of KYM's press 1 (KYM scene 111), and a
combo line whose scene runs two random motions at once (CMN 133), up to its `END` on frame 120 and on the first 107
updates after it. See [camera-format.md](camera-format.md#the-view).

**Bone cameras** (test 99): KYM scene 62's frame 135 matches test 90's capture within 1.6 of 255, best with no offset.

**Particles** (test 99): KYM scenes 62 and 54, live ([particles.md](particles.md#in-the-engine)).

**A round's start and end** (test 99, against the captures of tests 96 and 98): the clear colour is the same, the round
title differs by 0.23 of 255 and 開始 by 0.14. The round card shows on the same frame of the line. The last loser's
line, CMN 105 with `CAMERA_ANIM_CHAR`, differs by 1.54 outside the card.

**A counter's race** (test 99): in the parts compared, the frames of a race with the prompts pressed differ from the
game's by at most 0.5 of 255. A lost race, played in a test build whose side 0 loses, differs by a mean of 1.4–2.5 of
255, though the scenes behind the two races differ (test 102).

**The battle screen in the window** (test 102): on a fixed clock (`--window --out`), the hand's turn, the time bar, the
decide's short form after △, the bar-tip icon, the gauges' flashes and side 1's combo counter match the game update by
update ([battle-screen.md](battle-screen.md)).

**Menus** (test 99): `--menu --out` against test 93, one capture for each update ([menus.md](menus.md#in-the-engine)).

## Not done yet

- **Kept different from the PSP:** the engine's depth buffer has 24 bits and the PSP's 16. So the windows of CTY's far
  houses are whole in the engine and hatched in the game (test 100,
  [stage-format.md](stage-format.md#checked-in-the-running-game)).
- **Not handled yet:**
  - side 0's counter to a CPU special;
  - interrupts by side 0, including its △ answer to a CPU's missed special press
    ([battle-flow.md](battle-flow.md#drawing-and-the-cpus-choice)); a cut card's bar eases its 60 % over 30 frames
    rather than stopping part way; the odds of the dropped cut-in roll in a CPU's answer to a missed press (the
    engine takes AI +0x10, the game picks them by the CPU's +0x32C; read from the code; it changes only later random
    draws);
  - on the battle screen ([battle-screen.md](battle-screen.md)):
    - the hand's close held on its end frame, 255 (off screen; the engine stops drawing the hand on scene frame 40);
    - the hand standing open, idle and with its time limit stopped, while side 1's card or line 4 plays (mode 4, tests
      95, 97 and 102; the engine draws side 0's hand only while side 0 chooses and during the decide and the close);
    - ✕ on the hand (the front card is put back, a new one is drawn, and side 0's turn ends);
    - the white before round 1's title (the engine shows the stage's clear colour);
    - the decide's short form, by which the hand closes at a round's end;
    - the bar-tip icon's state 3 for a CPU special's push;
    - combo counts past 19, and side 1's label in net battles (always 敵 here);
  - rock-paper-scissors: it belongs to free battles, which the engine does not play;
  - side 0's early choice. While side 1's card plays, ○ already picks side 0's next card, and ✕ makes side 0's next turn
    one with no card ([battle-flow.md](battle-flow.md#the-round));
  - the font's own pace, which decides when a text first shows ([font-format.md](font-format.md#the-fonts-pace)). The
    engine has only fits for it: `hud::subtitle_shows` for a subtitle and `menu::dialog_shows` for a dialog;
  - between rounds and after a match: the reversal and its line, the replay offer, the one update of clear colour
    before the loser's line (seen twice, tests 98 and 99), the winner's line and the tutorial's page 24
    ([battle-flow.md](battle-flow.md#between-rounds), [menus.md](menus.md#after-a-story-battle)): the engine's own
    勝利/敗北 stands in for the winner's line;
  - the game's menus past the story list ([menus.md](menus.md)):
    - the start screen is the engine's own;
    - the deck editor (sequence 22: 語録選択して… in the list after a story battle plays on as 次へ, port-only);
    - before the list after a story battle: the after-movie playing with no press (the engine waits for Z on its 勝利
      first) and the item and save notices ([menus.md](menus.md#after-a-story-battle));
    - after that list: the game's fade back in, save and second fade (the engine fades to black once), and the white
      before the next battle (0.5 s after 再戦する, about 2 updates after 次へ);
    - the "Now Loading" screens (the engine shows 2 black frames);
    - the logo page's copyright notice and the boot before it, and the greetings of 24 and 25 December;
    - on the story list: 暦語録選択, the rank stamps and the saves (the stories opened and the ranks are kept in
      memory for the session; [menus.md](menus.md#the-story-list-page-13));
    - on the main menu: the "new" marks, the wallpaper and every item but シングルモード
      ([menus.md](menus.md#the-main-menu-page-2));
  - each side's model from setup words 4 and 5 (ID08163; [battle-flow.md](battle-flow.md#models)), and the game's
    random numbers for each scene;
  - the reset of one costume part of TUK, MEM and TUB at a scene's start (`FUN_00027dd4`);
  - the game's random swaps of a few common scenes (131 → 130 three times in ten). The automatic blink is
    not needed: no scene switches it on;
  - the motions' type-7 events (a tone from the character's bank, a node's slot; [motion-format.md](motion-format.md));
  - the game's global counter, which gives the start frame of CTY's part motions: the engine counts from the scene
    player's start ([stage-format.md](stage-format.md));
  - each character's special theme (BGM kind 10) and the 15-frame fade at a special's end
    ([audio-format.md](audio-format.md#how-the-game-plays-sound));
  - stopping a scene's voices and tones when the scene is cut: the engine plays them to their end
    ([audio-format.md](audio-format.md#how-the-game-plays-sound));
  - the 1 update more that a scene takes when its voice ends just under a whole update
    ([scene-opcodes.md](scene-opcodes.md#how-scenes-run));
  - reading and writing the save ([save-format.md](save-format.md));
  - the volume options (taken at 100), stage
    ambience (only free battles play it, [battle-flow.md](battle-flow.md#the-intro));
  - sprites: blend modes 0
    (an alpha test, no blending) and 3 (subtractive) would be drawn as 1, but no drawn quad uses them (test 82,
    [sprite-format.md](sprite-format.md#drawing)); only the unsorted draw order
    of `FUN_000f2e3c` (no z-sorted mode). The event track is not run; the game does not use it either.
- **Interpreter details still assumed:**
  - `RANDOM_MOTION`: the category swap for character model 0x1D is skipped (the engine draws base models only);
    the row's preset is taken modulo the preset count. This matters only on HAV, where the game crashed in test 100
    ([stage-format.md](stage-format.md#hav));
  - the order of a frame's interpolations relative to its commands.
- **Window mode:** `--battle … --window` played a whole match with keys posted to it ([testing.md](testing.md),
  test 40); `--line TUB:47 --char TUB --char KYM --window` played its scene (`TUB:51`) with sound and closed on Esc
  (test 83).
