// SPDX-License-Identifier: MPL-2.0
//! Scene viewer: a battle stage, characters playing motions, and the camera, drawn with the game's own data.
//! Set a view up by hand, or play one of the game's scenes with --scene.
//!
//!   kamimashita_engine [--iso FILE] [--eboot FILE] [--stage CLS] [--preset N]
//!               [--char CHR[:MOTION[:x,z,yaw]]]... [--camera FILE:SHOT[:anchor char]]
//!               [--scene CHR:N [--role R] [--lip ID[:ROW]] | --line CHR:N [--role R]]
//!               [--frames N] [--start F] [--out DIR] [--scale S] [--window]
//!               [--layout N] [--eye x,y,z --target x,y,z --fov RAD]   (override the preset / camera)
//!
//! --iso is the game's ISO; by default, the first .iso found beside the program, else in the current folder. The
//! engine decrypts the ISO's EBOOT itself (docs/release.md). --eboot uses another EBOOT, decrypted or not.
//! Characters default to the battle formation (x = -5 and +5, turned 45 degrees towards each other, as read from
//! the running game) playing their standing motion.
//! Without --camera the preset's stage camera is used. --scene plays scene N of SCENE_<CHR>.amb as side 0
//! with role R (the first --char is side 0, the second side 1); --start is then the first frame written.
//! --lip is the talk script's lip-sync line for the scene's voice (side 0's clipper file ID, mouth row 0 by
//! default); the tutorial's scene 52 uses --lip 4. --line plays talk line N of a character instead: its scene
//! and lip-sync line come from the line files (the tutorial: --line TUB:49).
//! Frames go to DIR/frame_NNNN.png, or to a window with --window.
//!
//!   kamimashita_engine [--iso FILE] [--eboot FILE] --battle CH:BT | other:N [--seed N] [--picks 1,c2,s]
//!               [--out DIR [--frames N] | --window]
//!
//! --battle plays a battle with the battle rules and prints each card, the bar and the gauges; --seed is the
//! starting state of the game's random numbers (which cards side 0 draws). --picks are side 0's first choices:
//! a hand slot's card (1-3), a combo from a slot (c1-c3) or a special (s); the engine's own rule plays the rest.
//! --out renders the match's scenes; --window plays it, with side 0's choices from the keys.
//!
//!   kamimashita_engine [--iso FILE] [--eboot FILE] --menu [--seed N] [--out DIR --frames N [--keys 120:start,200:circle]]
//!
//! --menu opens the title, as a run without options does. With --out its screens go to DIR/frame_NNNNN.png without a
//! window, one frame a game update; --keys presses a button at an update (start, circle, cross, triangle, square,
//! up, down, left, right, l, r). Prints each sound with its update. --start N skips the pictures before update N.
//! --battle with --window and --out does the same with the window's match, played with --keys.
//!
//! Tests: --sound-tap FILE writes what the window handed the sound device (before the volume) to a WAV and
//! prints how the device kept up. With the environment variable KAMIMASHITA_STATUS set to a file, the program
//! appends "first frame" to it when the window first draws, and an error that stops it.
mod audio;
mod battle;
mod disc;
mod eboot;
mod formats;
mod hud;
mod menu;
mod movie;
mod names;
mod particle;
mod pgf;
mod render;
mod result;
mod scene;
mod sprite;

use formats::*;
use glam::{Mat4, Vec3};
use render::Stencil;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

const STAGES: [&str; 16] = [
    "NSP", "CLS", "ROU", "HAI", "SGT", "TKS", "BRD", "HOS", "SRE", "KRM", "SRM", "CTY", "NSM",
    "NSN", "SRN", "HAV",
];
/// Battle character index -> name: camera slots (`<CHR>_EX.amc`) and motion table columns. 9 is unused.
const BATTLE: [&str; 12] = [
    "KYM", "HTG", "MYO", "NAD", "TUB", "KAN", "BLK", "MEM", "SNB", "", "KRN", "TUK",
];
/// Database files without a name in names_rom.csv: CAMERA_ANIM ids and MOTION_PLAY_TABLE rows.
const CAMERA_ANIM_TABLE: u32 = 8072;
const MOTION_TABLE: u32 = 8076;
/// CAMERA_ANIM_CHAR's table (row x battle character)
const CAMERA_TABLE: u32 = 8073;
/// FACE_SET_TABLE's tables, upper face and mouth (row x battle character)
const FACE_TABLES: [u32; 2] = [8075, 8078];
/// VOICE_START_TABLE's voices (row x battle character)
const REPLY_TABLE: u32 = 8079;
/// RANDOM_MOTION's default categories for side 0 and side 1 (FUN_0005c564)
const RANDOM_CATS: [u32; 2] = [8180, 8188];
/// Light setups (unnamed database file): u32 count 32, records of 0x118 bytes, two per stage; +4 = ambient RGB.
const LIGHT_TABLE: u32 = 8140;
/// Talk line files and their text files by battle index. The game loads the line files by raw file ID
/// (FUN_00049094; FUN_0004d050 maps battle index to slot); the text files are paired in BakeTranslation's game.py.
const TALK_LINES: [u32; 12] = [
    0x37D6, 0x37CD, 0x37DC, 0x37DF, 0x37E6, 0x37D0, 0x37C9, 0x37D9, 0x37E2, 0, 0x37D3, 0x37E9,
];
const TALK_TEXT: [u32; 12] = [
    14272, 14269, 14274, 14275, 14277, 14270, 14268, 14273, 14276, 0, 14271, 14278,
];
/// The system line a round starts with (slots 17/18): the screen shows its meters at once.
const ROUND_START_LINE: usize = 8;
/// The round's first card starts 53 frames into the start line: a CPU waits 45 updates before its first choice of a
/// round (player +0x5B0 = 45 from FUN_0003c538 while +0x5C4 is clear, which its interrupt decision sets later in the
/// round). Seen live in test 96: the start line's frame 52 was its last in two rounds.
const ROUND_START_CUT: u32 = 53;
const PSP_W: u32 = 480;
const PSP_H: u32 = 272;

struct Data {
    iso: disc::Iso,
    /// `rom/rom.cpk`, where every file but the movies and the font is
    rom: disc::Cpk,
    /// `rom/exrom.cpk`: the story's movies (`.pmf`) and their sound (`.adx`)
    exrom: disc::Cpk,
    /// the game's text font (outside the CPK archives, in the disc's file system)
    font: Vec<u8>,
    names: HashMap<String, u32>,
    registry: Registry,
    /// sound-effect banks read so far (`.phd`, `.pbd`), by name: a tone is decoded from them as it starts
    banks: std::sync::Mutex<HashMap<String, Bank>>,
    /// the sounds playing: one that starts again while it plays shares its samples
    decoded: std::sync::Mutex<HashMap<scene::Sound, std::sync::Weak<audio::Pcm>>>,
    /// files read so far, decompressed: scenes read the same models, motions and cameras again and again
    /// shortcut: kept for the whole run, never dropped (a match reads a few hundred MB at most)
    files: std::sync::Mutex<HashMap<u32, Vec<u8>>>,
}

/// A sound-effect bank's `.phd` and `.pbd`.
type Bank = (Vec<u8>, Vec<u8>);

impl Data {
    /// The game from the user's ISO. `eboot` is a file to use in place of the ISO's EBOOT (docs/release.md). The
    /// files' names are matched from the EBOOT's name lists each time (`names::build`).
    fn load(iso: &str, eboot: Option<&str>) -> Data {
        const DAMAGED: &str = "the ISO is damaged or incomplete; dump the disc again";
        let disc = disc::Iso::open(iso).unwrap_or_else(|e| panic!("the game's ISO {iso}: {e}"));
        let at = |path| {
            disc.find(path)
                .unwrap_or_else(|| panic!("{path} is not on {iso}"))
        };
        let rom = disc::Cpk::open(&disc, at("PSP_GAME/USRDIR/rom/rom.cpk").0).expect(DAMAGED);
        let exrom =
            disc::Cpk::open(&disc, at("PSP_GAME/USRDIR/rom/exrom.cpk").0).expect(DAMAGED);
        let (font_at, font_size) = at("PSP_GAME/USRDIR/rom/font/ESC_HGPMB.pgf");
        let font = disc.read(font_at, font_size as usize).expect("the font");
        let eboot = match eboot {
            Some(file) => std::fs::read(file).unwrap_or_else(|e| panic!("the EBOOT {file}: {e}")),
            None => {
                let (start, size) = at("PSP_GAME/SYSDIR/EBOOT.BIN");
                disc.read(start, size as usize).expect("the ISO's EBOOT.BIN")
            }
        };
        let eboot = if eboot.starts_with(b"\x7FELF") {
            eboot
        } else {
            eboot::decrypt(&eboot).unwrap_or_else(|e| panic!("the game's EBOOT can't be read: {e}"))
        };
        let mut ext = HashMap::new();
        let mut lists = std::collections::BTreeMap::new();
        for id in rom.ids() {
            let head = rom.head(&disc, id, 12).expect("a file of rom.cpk");
            let e = disc::ext(id, &head);
            ext.insert(id, e);
            // name_map.py reads lists only from .bin files
            if e == "bin"
                && head
                    .get(8..12)
                    .is_some_and(|m| m == b"rom/" || m == b"Targ")
                && let Some(l) = rom.file(&disc, id).and_then(|d| names::read_list(&d))
            {
                lists.insert(id, l);
            }
        }
        let names = names::build(&ext, &rom.groups, &lists, &eboot);
        Data {
            iso: disc,
            rom,
            exrom,
            font,
            names,
            registry: Registry::new(eboot),
            banks: Default::default(),
            decoded: Default::default(),
            files: Default::default(),
        }
    }
    fn file(&self, id: u32) -> Vec<u8> {
        // a battle thread that panicked here leaves the map whole: the window goes on
        let mut files = self
            .files
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let f = files.entry(id).or_insert_with(|| {
            let d = self.rom.file(&self.iso, id);
            d.unwrap_or_else(|| panic!("file ID{id:05} not found or not readable"))
        });
        f.clone()
    }
    /// File `id` of `exrom.cpk` (not kept: a movie is read once each time it plays)
    fn ex(&self, id: u32) -> Vec<u8> {
        let d = self.exrom.file(&self.iso, id);
        d.unwrap_or_else(|| panic!("exrom.cpk file ID{id:05} not found or not readable"))
    }
    fn id(&self, name: &str) -> u32 {
        *self
            .names
            .get(name)
            .unwrap_or_else(|| panic!("no file named {name}"))
    }
    fn named(&self, name: &str) -> Vec<u8> {
        self.file(self.id(name))
    }

    /// A scene's commands, "CHR:N" = entry N of `SCENE_<CHR>.amb`.
    fn scene(&self, sc: &str) -> Vec<scene::Cmd> {
        let (chr, n) = sc.split_once(':').expect("--scene CHR:N");
        let amb = self.named(&format!("rom/database/SCENE_{}.amb", chr.to_uppercase()));
        let n = n.parse::<usize>().expect("scene number");
        amb_entries(&amb).get(n).map_or_else(
            || {
                eprintln!("scene {sc}: no such entry, none played");
                vec![]
            },
            |s| scene::commands(s),
        )
    }

    /// --line CHR:N: what talk line N of the character plays (FUN_00031a94 -> FUN_000569d8): the scene from the
    /// character's scene table, or the common one when +0x74 < 0, and the lip-sync line and mouth row. Prints it.
    /// shortcut: FUN_000569d8's random swaps of a few common scenes (51/52, 119/128, 130/131) are not reproduced
    /// Returns the scene (on `stage`), the lip-sync line, the RANDOM_MOTION rows, the voice and the movie.
    /// With the listener's character, also the listener's scene (`FUN_00066270`), if the line has one.
    #[allow(clippy::type_complexity)]
    fn talk_line(
        &self,
        arg: &str,
        stage: usize,
        listener: Option<&str>,
    ) -> (String, Option<String>, [i32; 2], Option<u32>, Option<u32>, Option<String>) {
        let (chr, n) = arg.split_once(':').expect("--line CHR:N");
        let chr = chr.to_uppercase();
        let b = BATTLE
            .iter()
            .position(|c| *c == chr && !c.is_empty())
            .expect("--line: a battle character");
        let n: usize = n.parse().expect("--line line number");
        let line = talk_lines(&self.file(TALK_LINES[b])).swap_remove(n);
        let (table, id) = if line.scene >= 0 {
            (chr.as_str(), line.scene)
        } else {
            ("CMN", line.common)
        };
        let table_file = self.named(&format!("rom/database/scene_table_{}.bin", table.to_lowercase()));
        let rows = scene_table(&table_file, stage);
        let id = usize::try_from(id).expect("line has no scene");
        let s0 = rows[id];
        // the scene row's word 17 picks a row of the speaker's reaction table (the common table's, one column, for a
        // common scene), the listener's column in it a scene of the listener's own table (the stage's word if >= 1,
        // else word 0; -1 = none). 12 lines have one: every character's line 22 (common row 7: CMN 108) and MYO's
        // line 77 (read from the code and the files)
        let reaction = listener.and_then(|l| {
            if 4 + 72 * id + 72 > table_file.len() {
                return None;
            }
            let w17 = usize::try_from(i32_at(&table_file, 4 + 72 * id + 68)).ok()?;
            let file = format!("rom/database/scene_reaction_table_{}.bin", table.to_lowercase());
            let d = self.named(&file);
            let (o, owner) = if table == "CMN" {
                (4 + 0x44 * w17, "CMN")
            } else {
                (4 + 0x330 * w17 + 0x44 * BATTLE.iter().position(|c| *c == l && !c.is_empty())?, l)
            };
            if o + 0x44 > d.len() {
                return None;
            }
            let own = if stage < 16 { i32_at(&d, o + 4 * (stage + 1)) } else { 0 };
            let v = if own >= 1 { own } else { i32_at(&d, o) };
            (v >= 0).then(|| format!("{owner}:{v}"))
        });
        let text = strings(&self.file(TALK_TEXT[b]));
        let voice = usize::try_from(line.voice)
            .ok()
            .map(|v| self.registry.get(0, v)); // registry category 0: the 4,020-entry voice list
        let movie = usize::try_from(line.movie)
            .ok()
            .map(|m| self.registry.get(28, m)); // registry category 28: the 180 scene movies
        let name = |id: u32| {
            self.names
                .iter()
                .find(|e| *e.1 == id)
                .map_or("?", |e| e.0.as_str())
                .to_string()
        };
        println!(
            "{chr} line {n}: {}
  scene {table}:{s0} (id {id}), listener's {}, voice {} ({}), lip-sync {} row {}, movie {} ({})",
            usize::try_from(line.text - 1)
                .ok()
                .and_then(|t| text.get(t))
                .map_or("", |t| t.as_str()),
            reaction.as_deref().unwrap_or("-"),
            line.voice,
            voice.map_or("-".into(), name),
            line.lip,
            line.row,
            line.movie,
            movie.map_or("-".into(), name),
        );
        let lip = (line.lip >= 0).then(|| format!("{}:{}", line.lip, line.row));
        (
            format!("{table}:{s0}"),
            lip,
            line.random_rows.map(i32::from),
            voice,
            movie,
            reaction,
        )
    }

    /// The files of the listener's replies (REPLY_TABLE holds voice list entries, -1 = none).
    fn replies(&self) -> Vec<Vec<Option<u32>>> {
        let voice = |v: &i32| Some(self.registry.get(0, usize::try_from(*v).ok()?));
        int_table(&self.file(REPLY_TABLE), 12).iter().map(|row| row.iter().map(voice).collect()).collect()
    }

    /// --battle CH:BT | other:N: plays the battle with the battle rules and prints every card as CHR:LINE (render one
    /// with --line CHR:LINE), its type factor, the bar and both gauges. Hands are dealt as in the game: side 0 draws
    /// random undealt cards (`seed` is the random state), a story battle's CPU draws in order in the first round, at
    /// random after it, and plays its oldest card. The CPU starts specials and combos, lands their presses and
    /// sequences and counters with its AI record's odds. `me` makes side 0's choices and says whether side 0 landed
    /// each press and sequence and won each counter's 12-press race (battle::Auto: the engine's own rule, which lands
    /// them all and races one prompt every 3 frames, port-only); the tutorial's lessons are not played. Side 1 starts, as in every story and other battle
    /// (FUN_000353a4). `show` gets the (side, talk line) of every scene shown, in order, with the bar and gauges after
    /// the card it follows, its card's banner, what side 0 is asked to press during it, and its frames when an
    /// interrupt or a CPU's decided press cuts it. Returns the setup, the rounds won and side 0's award bits.
    #[allow(clippy::type_complexity)]
    fn battle(
        &self,
        arg: &str,
        seed: u32,
        me: &mut dyn battle::Me,
        show: &mut dyn FnMut(usize, usize, hud::Meters, Option<hud::Banner>, Option<battle::Input>, Option<(u32, bool)>),
    ) -> (battle::Setup, [usize; 2], u32) {
        let meters = |b: &battle::Battle| hud::Meters {
            bar: b.bar,
            gauge: b.gauge,
        };
        // a card's banner from its type factor (1.2 wins, 0.8 loses, else even) and its percent against the defender;
        // `combo` counts a combo's plays from 1 (0 for a normal card), `next` is the combo's next card (type, line)
        let banner =
            |side: usize, l: &TalkLine, f: f32, against: usize, combo: usize, next: Option<(i16, usize)>| hud::Banner {
                side,
                kind: l.kind,
                matchup: if f > 1.0 {
                    0
                } else if f < 1.0 {
                    1
                } else {
                    2
                },
                pct: l.against[against],
                combo,
                next,
                cut_in: false,
            };
        let eb = &self.registry.0;
        let s = battle::setup(eb, arg);
        assert_eq!(
            s.mode, 2,
            "--battle: an empty setup (chapter 0 has only battle 0)"
        );
        let deck = |side: usize| {
            let (file, col) = match (side, s.other) {
                (1, o) if o >= 0 => (battle::OTHER_DECKS[o as usize], 0),
                (1, _) => battle::story_deck(eb, s.chapter, s.battle).expect("opponent deck"),
                // chapter 0 deals the next battle's deck to the player; later ones use the save's deck
                _ if s.chapter == 0 && s.other < 0 => {
                    battle::story_deck(eb, 0, s.battle + 1).expect("player deck")
                }
                // shortcut: a new game's deck 0; decks edited in the game are in the (encrypted) save file
                _ => battle::new_game_deck(eb, s.chr[0], 0).expect("player deck"),
            };
            // shortcut: empty deck rows (-1) are dropped; the game would deal them
            let cards = battle::deck(&self.file(file), col);
            cards.into_iter().filter(|&c| c >= 0).collect::<Vec<_>>()
        };
        let mut rng = battle::Rng(seed);
        let lines = s.chr.map(|c| talk_lines(&self.file(TALK_LINES[c])));
        // the bonus rule tables (rules 1–3): the word manager's third file per character, ID line file − 2 (FUN_00049094)
        let tables = s.chr.map(|c| battle::bonus_table(&self.file(TALK_LINES[c] - 2)));
        let presses = s.chr.map(|c| battle::presses(&self.file(14307), c));
        let text = s.chr.map(|c| strings(&self.file(TALK_TEXT[c])));
        let name = s.chr.map(|c| BATTLE[c]);
        let tutorial = if s.tutorial {
            ", a tutorial played as a normal battle"
        } else {
            ""
        };
        println!("{} (side 0) vs {} (side 1){tutorial}", name[0], name[1]);
        let line_of = |side: usize, card: i32| {
            &lines[side][card as usize + battle::first_card_line(s.chr[side])]
        };
        let text_of = |side: usize, l: &TalkLine| {
            usize::try_from(l.text - 1)
                .ok()
                .and_then(|t| text[side].get(t))
                .map_or(String::new(), |t| t.clone())
        };
        // FUN_0003e3a4, FUN_0003d58c: a CPU uses specials and counters only against KYM (player +0x5AC)
        let cpu_specials = s.chr[0] == 0 && s.chr[1] != 0 && s.models[1] != 29;
        // a signed compare as in the game: negative odds never land
        let roll = |rng: &mut battle::Rng, odds: i16| ((rng.next() % 100) as i32) < odds as i32;
        // FUN_0002f174: a match is best of three rounds (setup +0x134 / +0x138 count the rounds won). Each round
        // starts with the bar and both gauges at 0 and side 1 attacking (FUN_000353a4).
        let mut won = [0; 2];
        // player +0x28 (Battle::used) lasts the match
        let mut used = [false; 2];
        let mut awards = 0;
        while won.iter().all(|&w| w < 2) {
            // the CPU's AI record follows the score: [its rounds, its opponent's]
            let ai = battle::ai_record(&self.file(14282), s.chapter, s.battle, [won[1], won[0]])
                .expect("AI record");
            let mut b = battle::Battle::new(s.chr);
            b.used = used;
            b.tables = tables.clone();
            // FUN_000350d8 -> FUN_0003c048 at every round's start (test 60): both decks are dealt again from the
            // setup and the last lines cleared (+0x324 = -1, a new Battle). Side 0 draws at random (+0x5CC = 1); a
            // story CPU draws in order only before the first round (FUN_0003d184), at random after it.
            let mut hands = [
                battle::Hand::new(deck(0), true),
                battle::Hand::new(deck(1), won != [0, 0]),
            ];
            hands.iter_mut().for_each(|h| h.refill(&mut rng));
            let mut side = 1;
            // side 0's longest combo this round, and whether its last turn was a finished special (result::awards)
            let (mut combo_most, mut finished) = (0, false);
            // the CPU's interrupt, decided during side 0's turn (battle::interrupt): a special starts side 1's next
            // turn, a cut-in card (the hand slot) is played as it (choice 3 is kept through the swap)
            let (mut special_next, mut cut_next) = (false, None);
            // port-only: side 0, the engine's or a human player, never interrupts (a missed special press: see the
            // shortcut at talk line 4 below)
            let interrupt =
                |b: &battle::Battle, l: &TalkLine, combo: bool, rng: &mut battle::Rng, h: &battle::Hand| {
                    let hand = [0, 1, 2].map(|i| h.slots[i].map(|p| line_of(1, h.deck[p])));
                    battle::interrupt(b, 1, cpu_specials, l, combo, &ai, hand, rng)
                };
            println!("round {}", won[0] + won[1] + 1);
            // slots 17/18: the first attacker's system line 8, after the round's title (hud::lead), cut by the
            // CPU's first card
            show(1, ROUND_START_LINE, meters(&b), None, None, Some((ROUND_START_CUT, false)));
            // state 0xF skips the win check while a cut-in waits: the cut-in card plays first
            while b.winner().is_none() || cut_next.is_some() {
                let say = |side: usize, card: i32, kind: &str, f: f32, b: &battle::Battle| {
                    let l = line_of(side, card);
                    let n = card as usize + battle::first_card_line(s.chr[side]);
                    println!(
                        "{}:{n:<3} {kind}type {} x{f:.1}  bar {:>5}  gauge {:>4} {:>4}  {}",
                        name[side],
                        l.kind,
                        b.bar,
                        b.gauge[0],
                        b.gauge[1],
                        text_of(side, l).replace('\n', " ")
                    );
                };
                // a cut-in card that starts a combo: its first line, played as the cut-in
                let mut cut_combo = None;
                if let Some(slot) = cut_next.take() {
                    // states 0 -> 2 -> 5: side 1's cut-in card in its own hand slot's scene, its push landing at
                    // frame 30; the reply only after a push of 300 or more. Side 0 attacks next.
                    // 割込 (prompt anim 49) and its tone show over the cut card's end (hud::Shown::cut_at).
                    let card = hands[1].play(slot).unwrap();
                    let l = line_of(1, card);
                    // FUN_0003f5e8: □ on a cut-in card that has a combo's next line also starts the combo (+0x330)
                    // and it stays a cut-in (+0x30 = 3); FUN_0003cc30 queues the combo, the hand refills at its end
                    let g = b.gauge[1];
                    if battle::starts_combo(l, g)
                        && hands[1].next_line(l, g, &[], |c| line_of(1, c)).is_some()
                    {
                        cut_combo = Some(card);
                    } else {
                        hands[1].refill(&mut rng);
                        let mut gauge = b.gauge;
                        gauge[1] = (gauge[1] - 100).max(0);
                        let f = b.cut_in(1, l);
                        say(1, card, "cut-in ", f, &b);
                        show(
                            1,
                            card as usize + battle::first_card_line(s.chr[1]),
                            hud::Meters {
                                gauge,
                                ..meters(&b)
                            },
                            Some(hud::Banner {
                                cut_in: true,
                                ..banner(1, l, f, s.chr[0], 0, None)
                            }),
                            None,
                            None,
                        );
                        if b.replies() {
                            show(0, battle::reply_line(s.chr[0]), meters(&b), None, None, None);
                        }
                        side = 0;
                        continue;
                    }
                }
                // shortcut: a round whose two decks run out ends at once (the bar's sign decides, a tie to side 0);
                // what the game does then is not checked; a special decided as an interrupt still plays first
                if !special_next && cut_combo.is_none() && hands.iter().all(|h| h.is_empty()) {
                    b.out_of_cards();
                    println!("both out of cards");
                    break;
                }
                let h = &hands[side];
                let gauge = b.gauge[side];
                let full = b.can_special(side);
                // FUN_000407b4: a hand card that starts a combo and has a next line; the CPU rolls for it first
                let starters: Vec<usize> = (0..3)
                    .filter(|&i| {
                        h.slots[i].is_some_and(|p| {
                            let l = line_of(side, h.deck[p]);
                            battle::starts_combo(l, gauge)
                                && h.next_line(l, gauge, &[], |c| line_of(side, c)).is_some()
                        })
                    })
                    .collect();
                // side 0's choice: its turn waits for one with no card left too (test 102)
                let pick =
                    (side == 0).then(|| {
                        let hand = [0, 1, 2].map(|i| {
                            h.slots[i].map(|p| {
                                let l = line_of(0, h.deck[p]);
                                battle::Card {
                                    line: h.deck[p] as usize + battle::first_card_line(s.chr[0]),
                                    kind: l.kind,
                                    factor: battle::factor(l.kind, b.last[1]),
                                    strength: battle::strength(l, s.chr[1]),
                                    text: text_of(0, l),
                                    cut_in: l.cut_in != 0 && gauge >= l.cost as i32,
                                }
                            })
                        });
                        me.turn(&b);
                        let c = me.choose(&hand, &starters, full);
                        assert!(
                            battle::allowed(c, &hand, &starters, full),
                            "side 0 can't play {c:?} now"
                        );
                        c
                    });
                finished = false;
                // outside the tutorial a CPU starts its special only as an interrupt (FUN_0003e3a4, mode 4)
                if (full && pick == Some(battle::Choice::Special)) || (side == 1 && special_next) {
                    // the start line, then a scene per press, side 0's asking for its press; line 3 after press 3
                    let cpu = side == 1;
                    // step 0 empties the attacker's gauge with the start line
                    let mut start = meters(&b);
                    start.gauge[side] = 0;
                    show(side, battle::special_line(side, cpu), start, None, None, None);
                    let mut lost = false;
                    let landed = b.special(side, |press, b| {
                        let p = presses[side][press - 1];
                        let input = (side == 0).then_some(battle::Input::Press(p));
                        // a CPU decides its press on its frame (FUN_00030efc): a landed one in a narrow window ends
                        // the scene 2 frames later, as side 0's decided presses do (hud::Prompt::ends; test 73)
                        let cpu = (side == 1).then(|| roll(&mut rng, ai.press[press - 1]));
                        let cut = cpu.filter(|&h| h && !p.wide()).map(|_| (p.frame + 2) as u32);
                        show(side, press - 1, meters(b), None, input.clone(), cut.map(|f| (f, false)));
                        let hit = match &input {
                            Some(i) => me.landed(i),
                            None => cpu.unwrap_or(false),
                        };
                        // FUN_0003039c / FUN_00030628: with each of side 0's presses a CPU with a full gauge and +0x28
                        // clear (FUN_0003d58c) presses a counter of its own (AI +2). A landed one plays the CPU's
                        // counter line (FUN_00036a44, state 0xC), then the race over its last frame (choice 5,
                        // FUN_00036064, state 0xD), then side 0's line for the race's outcome (FUN_00036b3c /
                        // FUN_00036abc, state 0xE). The press's scene ends first, 2 frames after a key decided the
                        // press (hud::Prompt::ends, test 73). shortcut: side 0 never counters
                        if side == 0 && cpu_specials && b.can_special(1) && roll(&mut rng, ai.counter) {
                            let race = battle::Input::Race {
                                prompts: battle::race_prompts(&mut rng),
                                rival: battle::cpu_race(ai.race, &mut rng),
                                start: 0,
                            };
                            let mut m = meters(b);
                            m.gauge = [0, 0];
                            show(1, battle::counter_line(1, true), m, None, Some(race.clone()), None);
                            let won = me.landed(&race);
                            println!("{} counters: {} {} the race", name[1], name[0], if won { "wins" } else { "loses" });
                            show(0, battle::race_line(true, won), m, None, None, None);
                            lost = !won;
                            return battle::Pressed::Race(won);
                        }
                        hit.into()
                    });
                    finished = side == 0 && landed == 3;
                    // a lost race: the CPU's special plays next (FUN_0003c970, state 0xF), then side 0 attacks
                    special_next = lost;
                    // line 3 after press 3; after a missed press the attacker's line 4 (slots 27/28, FUN_000394d4:
                    // state 0xA -> 0xB), played to its end once the press's scene has ended (test 97: KYM's press 2
                    // after a won race, TUB's press 1); none after a lost race, where the defender's special starts.
                    // Line 4 puts the defender in mode 4: a CPU decides as on a card (FUN_0003e3a4), but only its
                    // special acts (FUN_00035fa8: choice 3 drops to 1). It cuts line 4 and plays next (test 98: state
                    // 0xF on line 4's frame 46, the special's line after frame 49; battle::SPECIAL_CUT).
                    // The cut-in roll is gated, as on a card, by the CPU's +0x328: still side 0's last card
                    // (Battle::seen); none rolls, as line 4's +0x20 = 0 would.
                    // shortcut: side 0 never answers a CPU's miss (△ does in the game, test 98)
                    // shortcut: the cut-in roll takes the card odds (+0x10); the game picks them by +0x32C, the last
                    // line's combo flag (read from the code). Its cut-in is dropped either way.
                    if landed == 3 {
                        show(side, 3, meters(&b), None, None, None);
                    } else if !lost {
                        let last = b.seen[1].map_or(&lines[0][4], |i| &lines[0][i as usize]);
                        let answer = (side == 0)
                            .then(|| interrupt(&b, last, false, &mut rng, &hands[1]))
                            .flatten()
                            .filter(|c| matches!(c, battle::Cut::Special));
                        show(side, 4, meters(&b), None, None, answer.map(|_| (battle::SPECIAL_CUT, false)));
                        if answer.is_some() {
                            println!("{} answers the missed press with a special", name[1]);
                            special_next = true;
                        }
                    }
                    println!(
                        "{} special: {landed} of 3 presses  bar {:>5}  gauge {:>4} {:>4}",
                        name[side], b.bar, b.gauge[0], b.gauge[1]
                    );
                    side ^= 1;
                    continue;
                }
                let combo = match (side, pick) {
                    _ if cut_combo.is_some() => None,
                    // the CPU's roll is drawn every turn; a second number picks among the starters
                    (1, _) if roll(&mut rng, ai.combo) && !starters.is_empty() => {
                        Some(starters[rng.next() as usize % starters.len()])
                    }
                    (0, Some(battle::Choice::Combo(slot))) => Some(slot),
                    _ => None,
                };
                let first = match (cut_combo, combo) {
                    (Some(card), _) => Some(card),
                    (None, Some(slot)) => hands[side].play(slot),
                    _ => None,
                };
                if let Some(mut card) = first {
                    // choice 2: each line pushes; a landed button sequence (gauge −100) plays the next one
                    let mut done = vec![];
                    // decided 45 frames into the first line: a special waits for the combo's end, a cut-in cuts it
                    let cut = match side {
                        0 => interrupt(&b, line_of(0, card), true, &mut rng, &hands[1]),
                        _ => None,
                    };
                    special_next = cut == Some(battle::Cut::Special);
                    if let Some(battle::Cut::CutIn(c)) = cut {
                        cut_next = Some(c);
                    }
                    // the cut-in's first line: gauge −100 shown with it, its gain with the next scene
                    let mut cut_in = cut_combo.is_some();
                    loop {
                        let l = line_of(side, card);
                        let gauge = b.gauge;
                        let (f, kind) = match (cut_next, cut_in) {
                            (Some(_), _) => (b.cut(side, l, true), "cut combo "),
                            (None, true) => (b.cut_in(side, l), "cut-in combo "),
                            (None, false) => (b.combo_line(side, l), "combo "),
                        };
                        say(side, card, kind, f, &b);
                        let mut shown = meters(&b);
                        if cut_in {
                            shown.gauge = gauge;
                            shown.gauge[side] = (gauge[side] - 100).max(0);
                        }
                        // the next line and its buttons, which side 0 presses during this line's scene
                        // shortcut: the combo stops at a win; the game's check there is not read yet
                        let next = match b.winner() {
                            Some(_) => None,
                            None => {
                                hands[side].next_line(l, b.gauge[side], &done, |c| line_of(side, c))
                            }
                        };
                        let coming = next.map(|p| {
                            let c = hands[side].deck[p];
                            (line_of(side, c).kind, c as usize + battle::first_card_line(s.chr[side]))
                        });
                        // shortcut: a cut line's sequence is not drawn (the cut-in cancels it, battle::CUT)
                        let buttons = next
                            .filter(|_| cut_next.is_none())
                            .map(|_| battle::sequence(l.class, &mut rng));
                        let input = buttons
                            .clone()
                            .filter(|_| side == 0)
                            .map(battle::Input::Sequence);
                        show(
                            side,
                            card as usize + battle::first_card_line(s.chr[side]),
                            shown,
                            Some(hud::Banner {
                                cut_in,
                                ..banner(side, l, f, s.chr[side ^ 1], done.len() + 1, coming)
                            }),
                            input.clone(),
                            cut_next.map(|_| (battle::CUT, true)),
                        );
                        cut_in = false;
                        if side == 0 {
                            combo_most = combo_most.max(done.len() + 1);
                        }
                        let (Some(p), Some(buttons)) = (next, buttons) else {
                            break;
                        };
                        let next = hands[side].use_line(p);
                        done.push(next);
                        // FUN_00030c88: the CPU rolls once with AI +0x16/+0x18/+0x1A
                        let landed = match &input {
                            Some(i) => me.landed(i),
                            None => roll(&mut rng, ai.sequence[done.len().min(2)]),
                        };
                        let names = buttons.iter().map(|&k| ["△", "○", "✕", "□"][k as usize]);
                        println!(
                            "  sequence {} {}",
                            names.collect::<String>(),
                            if landed { "landed" } else { "missed" }
                        );
                        if !landed {
                            break;
                        }
                        b.gauge[side] -= 100;
                        card = next;
                    }
                    // slot 9 after the combo's last line, as after a card; none after a cut line
                    if cut_next.is_none() && b.replies() {
                        show(
                            side ^ 1,
                            battle::reply_line(s.chr[side ^ 1]),
                            meters(&b),
                            None,
                            None,
                            None,
                        );
                    }
                    hands[side].refill(&mut rng);
                    side ^= 1;
                    continue;
                }
                let slot = match pick {
                    Some(battle::Choice::Card(slot)) => Some(slot),
                    _ if side == 1 => hands[side].oldest(),
                    _ => None,
                };
                if let Some(card) = slot.and_then(|slot| hands[side].play(slot)) {
                    hands[side].refill(&mut rng);
                    let gauge = b.gauge;
                    let l = line_of(side, card);
                    // a CPU defender decides 45 frames into side 0's card; an interrupt cuts it at frame 52, and a
                    // cut-in (choice 3) shows 割込 first
                    let cut = match side {
                        0 => interrupt(&b, l, false, &mut rng, &hands[1]),
                        _ => None,
                    };
                    let f = match cut {
                        Some(_) => b.cut(side, l, false),
                        None => b.play(side, l),
                    };
                    say(side, card, if cut.is_some() { "cut " } else { "" }, f, &b);
                    // the card moves the bar; the attacker's gauge rises with the reply (state 6)
                    show(
                        side,
                        card as usize + battle::first_card_line(s.chr[side]),
                        hud::Meters {
                            gauge,
                            ..meters(&b)
                        },
                        Some(banner(side, l, f, s.chr[side ^ 1], 0, None)),
                        None,
                        cut.map(|c| match c {
                            battle::Cut::CutIn(_) => (battle::CUT, true),
                            battle::Cut::Special => (battle::SPECIAL_CUT, false),
                        }),
                    );
                    // slot 9: the defender's reply (battle::reply_line), only after a push of 300 or more
                    // (Battle::replies) and not after a cut card; the attacker's gauge then rises with the next scene
                    if cut.is_none() && b.replies() {
                        show(
                            side ^ 1,
                            battle::reply_line(s.chr[side ^ 1]),
                            meters(&b),
                            None,
                            None,
                            None,
                        );
                    }
                    special_next = cut == Some(battle::Cut::Special);
                    if let Some(battle::Cut::CutIn(c)) = cut {
                        cut_next = Some(c);
                    }
                } else {
                    // no card: the turn plays NO_CARD_LINE and the bar stays; FUN_0003c98c sets +0x324 = −1, so the
                    // next card against this side wins its matchup (Battle::last)
                    // the CPU decides on side 0's turn with no card as on a card, but with no last line (its +0x328 is
                    // −1) nothing forbids its cut-in (FUN_0003e3a4; its special seen live, test 102: state 0xF on the
                    // line's frame 46, the special's line after frame 49)
                    let cut = match side {
                        0 => interrupt(&b, &lines[0][battle::NO_CARD_LINE], false, &mut rng, &hands[1]),
                        _ => None,
                    };
                    hands[side].refill(&mut rng);
                    (b.last[side], b.seen[side ^ 1]) = (None, None);
                    println!("{} plays no card", name[side]);
                    let cut_at = cut.map(|c| match c {
                        battle::Cut::CutIn(_) => (battle::CUT, true),
                        battle::Cut::Special => (battle::SPECIAL_CUT, false),
                    });
                    show(side, battle::NO_CARD_LINE, meters(&b), None, None, cut_at);
                    special_next = cut == Some(battle::Cut::Special);
                    if let Some(battle::Cut::CutIn(c)) = cut {
                        cut_next = Some(c);
                    }
                }
                side ^= 1;
            }
            let w = b.winner().unwrap();
            won[w] += 1;
            if w == 0 {
                awards |= result::awards(combo_most, finished);
            }
            used = b.used;
            println!("side {w} ({}) wins the round", name[w]);
            // slot 14: the loser's line, and the round card over it (hud::ROUND_END). The game draws its random
            // number from the one state; here from a copy, so a seed's choices do not depend on it
            let (l, last) = (w ^ 1, won[w] == 2);
            let line = battle::lost_line(s.chr[l], s.models[l], last, battle::Rng(rng.0).next());
            show(l, line, meters(&b), None, None, None);
        }
        let w = usize::from(won[1] == 2);
        println!(
            "side {w} ({}) wins the match {}-{}",
            name[w],
            won[w],
            won[w ^ 1]
        );
        (s, won.map(|w| w as usize), awards)
    }

    /// The text of battle character `chr`'s talk line `line` (line +0x08: a string of its text file, from 1), line
    /// breaks kept, and its subtitle's page time (line +0x0A).
    fn line_text(&self, chr: usize, line: usize) -> (String, i16) {
        // a turn with no card shows text 1:7 (FUN_0003706c with line −1; system text group 1, ID14266), not line
        // 32's own (none)
        if line == battle::NO_CARD_LINE {
            return (strings(&self.file(14266)).get(7).cloned().unwrap_or_default(), -1);
        }
        let lines = talk_lines(&self.file(TALK_LINES[chr]));
        let (n, page) = lines.get(line).map_or((0, -1), |l| (l.text, l.page));
        let text = strings(&self.file(TALK_TEXT[chr]));
        let text = usize::try_from(n - 1).ok().and_then(|t| text.get(t));
        (text.cloned().unwrap_or_default(), page)
    }

    /// The text of the combo card that follows a banner's line, "" for none.
    fn next_card_text(&self, s: &battle::Setup, banner: Option<&hud::Banner>) -> String {
        banner
            .and_then(|b| b.next.map(|(_, line)| self.line_text(s.chr[b.side], line).0))
            .unwrap_or_default()
    }

    /// Side 0's lip-sync line "ID[:ROW]": ID indexes the character's clipper list (registry categories 0x0C-0x15,
    /// one per character, found by their first file `B_<CHR>_000.bip`).
    fn lip(&self, chr: &str, arg: &str) -> scene::Lip {
        let (id, row) = arg.split_once(':').unwrap_or((arg, "0"));
        let (lower, first) = (chr.to_lowercase(), format!("B_{chr}_000.bip"));
        let list = self.id(&format!("rom/clipper/{lower}/{first}"));
        let cat = (0x0C..=0x15)
            .find(|&c| self.registry.get(c, 0) == list)
            .expect("clipper list");
        scene::Lip {
            levels: bip(&self.file(self.registry.get(cat, id.parse().expect("--lip ID")))),
            row: row.parse().expect("--lip ROW"),
            table: MouthTable::parse(
                &self.named(&format!("rom/database/model_clipper_{lower}.bin")),
            ),
        }
    }

    /// Decodes a sound a scene started: an ADX file, or a tone of a sound-effect bank (`es_s_btl`, the
    /// character's `es_s_<chr>`, or the menus' `es_s_sys`).
    fn sound(&self, s: &scene::Sound) -> Option<Arc<audio::Pcm>> {
        let mut decoded = self.decoded.lock().unwrap();
        if let Some(playing) = decoded.get(s).and_then(|p| p.upgrade()) {
            return Some(playing);
        }
        let pcm = Arc::new(self.decode(s)?);
        decoded.insert(*s, Arc::downgrade(&pcm));
        Some(pcm)
    }

    fn decode(&self, s: &scene::Sound) -> Option<audio::Pcm> {
        let (name, id) = match *s {
            scene::Sound::File(id) => return audio::adx(&self.file(id)),
            scene::Sound::Se { chr, id } => (chr.map_or("btl", |c| BATTLE[c]).to_lowercase(), id),
            scene::Sound::Sys(id) => ("sys".to_string(), id),
        };
        let mut banks = self.banks.lock().unwrap();
        let (phd, pbd) = banks.entry(name).or_insert_with_key(|n| {
            let bank = |ext| self.named(&format!("rom/sound/sebank/es_s_{n}.{ext}"));
            (bank("phd"), bank("pbd"))
        });
        let (off, size, rate, gain) = audio::tone(phd, usize::try_from(id).ok()?)?;
        Some(audio::Pcm {
            gain,
            ..audio::vag(pbd.get(off..off + size)?, rate)
        })
    }

    /// A battle character's motion tables (`motion_no_<chr>.bin`, `.bsk`, motion list); None for others.
    fn cast(&self, chr: &str) -> Option<scene::Cast> {
        let b = BATTLE.iter().position(|n| !n.is_empty() && *n == chr)?;
        let bsk = bsk_motions(&self.file(self.registry.get(8, b)));
        let n = bsk
            .iter()
            .flatten()
            .map(|b| b.0)
            .max()
            .map_or(0, |m| m as usize + 1);
        Some(scene::Cast {
            chr: b,
            numbers: motion_numbers(&self.named(&format!(
                "rom/database/motion_no_{}.bin",
                chr.to_lowercase()
            ))),
            files: (0..n).map(|i| self.registry.get(0x29 + b, i)).collect(),
            bsk,
            random: int_table(
                &self.named(&format!(
                    "rom/database/random_motion_{}.bin",
                    chr.to_lowercase()
                )),
                18,
            ),
        })
    }
}

/// A character model and its texture set.
struct Actor {
    model: Model,
    tex_set: usize,
    /// the hair shadow: each volume's attach slot and model, and the ball that darkens what lies in them
    volumes: Vec<(usize, Model)>,
    ball: Vec<Vertex>,
}

/// The hair shadow's ball round the origin: 6 x 12 facets of 30 degrees (FUN_00145854).
fn ball(radius: f32, col: [f32; 4]) -> Vec<Vertex> {
    let at = |a: u32, b: u32| {
        let (sin, cos) = (30.0 * a as f32).to_radians().sin_cos();
        let (x, z) = (30.0 * b as f32).to_radians().sin_cos();
        let pos = [x * sin * radius, cos * radius, z * sin * radius];
        Vertex { pos, col, ..Default::default() }
    };
    (0..6)
        .flat_map(|a| (0..12).map(move |b| (a, b)))
        .flat_map(|(a, b)| {
            let (p, q, r, s) = (at(a, b), at(a + 1, b), at(a, b + 1), at(a + 1, b + 1));
            [p, q, r, q, s, r]
        })
        .collect()
}

/// The matrix of attach slot `slot` with the nodes at `nodes` (FUN_00028638); identity without its node.
fn attach(model: &Model, nodes: &[Mat4], world: Mat4, slot: usize) -> Mat4 {
    match model.parts.get(slot) {
        Some(&Some(node @ 1..)) => world * nodes[node],
        _ => Mat4::IDENTITY,
    }
}

/// World-space vertices and normals of every draw of a model in a pose. With `ambient`, materials with
/// lighting on (flag bit 0) get the GE's colour for lighting with only the ambient term: ambient light x
/// material ambient (flag bit 2) or x vertex colour. The characters' lights are black (docs/lighting.md).
/// `slots` = (node, slot) of swapped parts: a variant's meshes replace the node's, slot < 0 hides it.
fn vertices(
    model: &Model,
    world: Mat4,
    pose: &[NodePose],
    ambient: Option<Vec3>,
    slots: &[(usize, i32)],
) -> Vec<Part> {
    let (nodes, skinned) = model.pose(pose);
    // slots outside AMG 0 have variant meshes; the others draw the node's own
    let swapped = |n: usize| {
        slots
            .iter()
            .any(|&(m, s)| m == n && (s < 0 || model.variants.contains_key(&(n, s))))
    };
    let variants = slots.iter().filter_map(|k| model.variants.get(k)).flatten();
    model
        .draws
        .iter()
        .filter(|d| !swapped(d.node))
        .chain(variants)
        .map(|d| {
            let m = world * nodes[d.node];
            let m3 = glam::Mat3::from_mat4(m);
            let lit = ambient.filter(|_| d.flags & 1 != 0).map(|a| {
                let mat = if d.flags & 4 != 0 {
                    Some(Vec3::from_slice(&d.ambient))
                } else {
                    None
                };
                (a, mat)
            });
            let verts = d
                .verts
                .iter()
                .zip(&d.src)
                .map(|(v, s)| {
                    let (p, n) = s
                        .and_then(|s| skinned.get(&s))
                        .map_or((Vec3::from(v.pos), Vec3::from(v.nrm)), |&(p, n)| (p, n));
                    let mut col = v.col;
                    if let Some((a, mat)) = lit {
                        let c = a * mat.unwrap_or(Vec3::from_slice(&v.col));
                        col[..3].copy_from_slice(&c.min(Vec3::ONE).to_array());
                    }
                    Vertex {
                        pos: m.transform_point3(p).into(),
                        nrm: (m3 * n).normalize_or_zero().into(),
                        col,
                        ..*v
                    }
                })
                .collect();
            (verts, d.texture, d.flags, d.blend, m.transform_point3(d.centre))
        })
        .collect()
}

struct Args {
    iso: String,
    eboot: Option<String>,
    stage: usize,
    preset: usize,
    chars: Vec<String>,
    camera: Option<String>,
    scene: Option<String>,
    /// --line: the listener's scene, if the line has one
    listener: Option<String>,
    role: usize,
    lip: Option<String>,
    line: Option<String>,
    battle: Option<String>,
    /// --movie: the movie table's row a, b, c (FUN_0007a784)
    movie: Option<[usize; 3]>,
    seed: u32,
    /// --battle: side 0's first choices
    picks: std::collections::VecDeque<battle::Choice>,
    /// --line: the line's RANDOM_MOTION category rows (scene player +0x64 / +0x68)
    random_rows: [i32; 2],
    /// --line: the line's voice file and movie file
    voice: Option<u32>,
    line_movie: Option<u32>,
    frames: Option<u32>,
    start: f32,
    out: String,
    /// --out was given: --battle then renders its scenes
    out_given: bool,
    scale: u32,
    window: bool,
    /// the start screen (also when the program is run without options)
    menu: bool,
    /// --menu with --out: the buttons pressed, each with its update
    keys: Vec<(u32, winit::keyboard::KeyCode)>,
    /// --seed was given; else each match the window starts takes a new one
    seeded: bool,
    /// --background: the window opens without focus, left of every monitor (for tests that must not take the desktop)
    background: bool,
    /// --sound-tap: the WAV file for what the sound device was handed
    sound_tap: Option<String>,
    layout: Option<usize>,
    raw_cam: Option<CameraState>,
}

fn args() -> Args {
    let mut a = Args {
        iso: String::new(),
        eboot: None,
        stage: 1,
        preset: 0,
        chars: vec![],
        camera: None,
        scene: None,
        role: 0,
        lip: None,
        line: None,
        battle: None,
        movie: None,
        seed: 1,
        picks: Default::default(),
        random_rows: [-1, -1],
        voice: None,
        line_movie: None,
        listener: None,
        frames: None,
        start: 0.0,
        out: "frames".into(),
        out_given: false,
        scale: 2,
        window: false,
        menu: false,
        keys: vec![],
        seeded: false,
        background: false,
        sound_tap: None,
        layout: None,
        raw_cam: None,
    };
    let vec = |s: String| -> Vec3 {
        Vec3::from_slice(
            &s.split(',')
                .map(|n| n.parse().unwrap())
                .collect::<Vec<f32>>(),
        )
    };
    let mut raw = CameraState {
        eye: Vec3::ZERO,
        target: Vec3::ZERO,
        roll: 0.0,
        fov: 0.6109,
    };
    let mut it = std::env::args().skip(1);
    while let Some(k) = it.next() {
        let mut v = || it.next().unwrap_or_else(|| panic!("{k} needs a value"));
        match k.as_str() {
            "--iso" => a.iso = v(),
            "--eboot" => a.eboot = Some(v()),
            "--stage" => {
                let s = v();
                a.stage = s.parse().unwrap_or_else(|_| {
                    STAGES
                        .iter()
                        .position(|n| n.eq_ignore_ascii_case(&s))
                        .expect("stage name")
                })
            }
            "--preset" => a.preset = v().parse().unwrap(),
            "--char" => a.chars.push(v()),
            "--camera" => a.camera = Some(v()),
            "--scene" => a.scene = Some(v()),
            "--role" => a.role = v().parse().unwrap(),
            "--lip" => a.lip = Some(v()),
            "--line" => a.line = Some(v()),
            "--battle" => a.battle = Some(v()),
            "--movie" => {
                let n: Vec<usize> = v().split(',').map(|n| n.parse().unwrap()).collect();
                a.movie = Some(n.try_into().expect("--movie A,B,C"));
            }
            "--seed" => (a.seed, a.seeded) = (v().parse().unwrap(), true),
            "--menu" => a.menu = true,
            "--keys" => a.keys = window::parse_keys(&v()),
            "--picks" => a.picks = battle::parse_picks(&v()),
            "--frames" => a.frames = Some(v().parse().unwrap()),
            "--start" => a.start = v().parse().unwrap(),
            "--out" => (a.out, a.out_given) = (v(), true),
            "--scale" => a.scale = v().parse().unwrap(),
            "--window" => a.window = true,
            "--background" => (a.window, a.background) = (true, true),
            "--sound-tap" => a.sound_tap = Some(v()),
            "--layout" => a.layout = Some(v().parse().unwrap()),
            "--eye" => (raw.eye, a.raw_cam) = (vec(v()), Some(raw)),
            "--target" => raw.target = vec(v()),
            "--fov" => raw.fov = v().parse().unwrap(),
            _ => panic!("unknown argument {k} (see the comment at the top of src/main.rs)"),
        }
    }
    // The ISO is looked for beside the program, then in the current folder.
    let near = |want: &dyn Fn(&str) -> bool| -> String {
        let exe = std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(PathBuf::from));
        let dirs = exe.into_iter().chain(std::env::current_dir().ok());
        let found = dirs
            .filter_map(|d| std::fs::read_dir(d).ok())
            .flatten()
            .flatten()
            .find(|e| want(&e.file_name().to_string_lossy().to_lowercase()));
        found.map_or(String::new(), |e| e.path().to_string_lossy().into_owned())
    };
    if a.iso.is_empty() {
        a.iso = near(&|n| n.ends_with(".iso"));
    }
    assert!(
        !a.iso.is_empty(),
        "the game's ISO is needed: --iso FILE, or put it beside the program"
    );
    assert!(a.role < 2, "--role is 0 or 1");
    a.raw_cam = a.raw_cam.map(|_| raw);
    a
}

/// A draw in world space: vertices, texture id, material flags, GE blend function, the mesh's middle.
type Part = (Vec<Vertex>, i32, u32, u32, Vec3);
/// GE blend function 0xA2: src x src alpha + dst x FIX, with FIX B = white in the game's display list
const ADDITIVE: u32 = 0xA2;

/// A character draw in world space: vertices, texture id, material flags, blend function, texture set, shade map,
/// and the hair shadow's step.
type Posed = (Vec<Vertex>, i32, u32, u32, usize, Option<(usize, i32)>, Stencil);

/// A sprite quad in clip space: vertices, texture key, additive, draw priority, flash.
type SpriteDraw = (Vec<Vertex>, Option<(usize, i32)>, bool, i32, [f32; 4]);
/// A loaded sprite resource: its animations and each texture's size.
type SpriteFile = (sprite::Ama, HashMap<i32, (u32, u32)>);

/// Scene sprite resources: ID08246 rows {`.ama` index (registry category 9), `.amt` index (category 10), 0}.
const SPRITE_FILES: u32 = 8246;
/// SPRITE_SHOW_CHAR's table (row x battle character) and SPRITE_SHOW_STAGE's (row x stage)
const SPRITE_CHAR_TABLE: u32 = 8077;
const SPRITE_STAGE_TABLE: u32 = 8080;
/// texture sets of sprite files: this + the resource number
const SPRITE_SET: usize = 1000;
/// Scene particle resources: ID08178 rows of 7, the `.ame` index first (registry category 11, whose entry 11 is
/// `cmn_texture.amt`, the texture file of every row), and the set of its textures
const PARTICLE_FILES: u32 = 8178;
const PARTICLE_SET: usize = 999;

/// The models: rows of 14, word 0 the `.amo`'s index in registry category 2; and their hair shadows
const MODEL_TABLE: u32 = 8163;
const HAIR_SHADOWS: u32 = 8071;
/// The shade maps: a row per battle character, a column per stage, indices in registry category 0x1B
const SHADE_MAPS: u32 = 8070;

/// The stage, the models, the loaded motions, and the scene player that moves them.
struct Scene {
    actors: Vec<Actor>,
    stage: Stage,
    stage_models: Vec<Model>,
    /// each stage part's motion, if it has one
    part_motions: Vec<Option<Motion>>,
    /// the layout's parts as the last frame stepped shows them
    parts: Vec<Part>,
    layout: Option<usize>,
    player: scene::Player,
    motions: HashMap<u32, Motion>,
    /// the stage's ambient light for characters (ID08140)
    ambient: Vec3,
    /// each character's shade map texture
    sdm: Vec<Option<(usize, i32)>>,
    /// --camera's anchor character (free view only; scene cameras are never anchored)
    anchor: Mat4,
    raw_cam: Option<CameraState>,
    /// last scene frame stepped
    now: i32,
    /// first frame shown
    first: i32,
    sprite_rows: Vec<Vec<i32>>,
    /// per sprite resource: the animations and each texture's size (for the texel UVs)
    sprite_files: HashMap<usize, SpriteFile>,
    particle_rows: Vec<Vec<i32>>,
    /// the scene's movie (MOVIE_START), with the frame it started on
    movie: Option<(i32, movie::Movie)>,
}

impl Scene {
    fn build(a: &Args, data: &Data, r: &mut render::Renderer) -> Scene {
        // stage: registry category 4, s + 0x00 models ... s + 0x60 layouts (docs/stage-format.md)
        let s = a.stage;
        let reg = |k: usize| data.file(data.registry.get(4, s + k));
        let stage = Stage::parse(&reg(0x20), &reg(0x30), &reg(0x40), &reg(0x50), &reg(0x60));
        let stage_models = amb_entries(&reg(0)).into_iter().map(Model::parse).collect();
        let part_motions = (stage.parts.iter())
            .map(|p| Some(Motion::parse(&data.file(data.registry.get(4, p.anim?)))))
            .collect();
        r.add_textures(0, &textures(&reg(0x10)));
        r.add_textures(PARTICLE_SET, &textures(&data.file(data.registry.get(11, 11))));
        assert!(
            a.preset < stage.presets.len(),
            "preset {} out of range ({} presets)",
            a.preset,
            stage.presets.len()
        );
        let scene_mode = a.scene.is_some();

        // characters: CHR[:MOTION[:x,z,yaw]]
        let (mut actors, mut states, mut sdm) = (Vec::new(), Vec::new(), Vec::new());
        let mut casts = [None, None];
        for (i, c) in a.chars.iter().enumerate() {
            let mut f = c.split(':');
            let chr = f.next().unwrap().to_uppercase();
            let amo = data.id(&format!("rom/chara/{chr}/{chr}.amo"));
            let model = Model::parse(&data.file(amo));
            let models = int_table(&data.file(MODEL_TABLE), 14);
            let number =
                (models.iter()).position(|row| data.registry.get(2, row[0] as usize) == amo);
            let hair = number.and_then(|n| hair_shadow(&data.file(HAIR_SHADOWS), n));
            r.add_textures(
                1 + i,
                &textures(&data.named(&format!("rom/chara/{chr}/{chr}.amt"))),
            );
            let cast = data.cast(&chr);
            // the character's shade map on this stage (FUN_000686f0); a costume takes its character's row
            let shade = number.and_then(|n| {
                let maps = int_table(&data.file(SHADE_MAPS), STAGES.len());
                let map = usize::try_from(*maps.get(models[n][2] as usize)?.get(s)?).ok()?;
                let texs = textures(&data.file(data.registry.get(0x1B, map)));
                let first = *texs.keys().min()?;
                r.add_textures(100 + i, &texs);
                Some((100 + i, first))
            });
            sdm.push(shade);
            let play = match f.next().filter(|m| !m.is_empty()) {
                Some(m) => Some((None, data.id(&format!("rom/chara/{chr}/MOTION/{m}.amm")))),
                // motion number 0: standing
                None => cast.as_ref().and_then(|c| Some((Some(0), c.by_number(0)?))),
            }
            .map(|(number, file)| scene::Play {
                file,
                t0: 1, // frame `start` at frame 0
                start: if scene_mode { 0.0 } else { a.start },
                looped: true,
                number,
                frames: u32_at(&data.file(file), 0x20),
                blend: 0.0,
                from: None,
                hold: None,
            });
            let world = match f.next() {
                Some(p) => {
                    let v: Vec<f32> = p.split(',').map(|n| n.parse().unwrap()).collect();
                    Mat4::from_translation(Vec3::new(v[0], 0.0, v[1]))
                        * Mat4::from_rotation_y(v[2].to_radians())
                }
                None => scene::formation(i.min(1) ^ a.role),
            };
            if i < 2 {
                casts[i] = cast;
            }
            states.push(scene::Actor {
                world,
                visible: true,
                play,
                face: [0; 4],
                drive: [true; 4],
                pupils: [0.0; 2],
                tint: None,
            });
            actors.push(Actor {
                model,
                tex_set: 1 + i,
                volumes: hair.as_ref().map_or(vec![], |h| {
                    let file = data.file(data.registry.get(0x17, h.file));
                    let models = amb_entries(&file);
                    (h.volumes.iter().take(scene::MANY)) // the files have at most 14
                        .filter_map(|&(slot, n)| Some((slot, Model::parse(models.get(n)?))))
                        .collect()
                }),
                ball: hair.map_or(vec![], |h| ball(h.radius, h.color)),
            });
        }

        // scene commands, and the tables they index
        let cmds = a.scene.as_ref().map_or(vec![], |sc| {
            assert_eq!(actors.len(), 2, "--scene needs two --char (side 0, side 1)");
            data.scene(sc)
        });
        let cam_anims = int_table(&data.file(CAMERA_ANIM_TABLE), 2)
            .iter()
            .map(|row| {
                let name = match row[0] {
                    12 => "CHR_RND".to_string(),
                    slot => format!("{}_EX", BATTLE.get(slot as usize)?),
                };
                let id = data.names.get(&format!("rom/camera/{name}.amc"))?;
                Some((*id, row[1] as usize))
            })
            .collect();
        // preset cameras (SCENE_PRESET, FUN_0000c0d8): ranges 0-1 (P files) = shot 0 held at frame n,
        // ranges 2-3 (M files) = shot n played from frame 0
        let preset_cams = stage
            .presets
            .iter()
            .map(|p| match stage.camera_shot(p.camera) {
                Some((k, n)) => {
                    let file = data.registry.get(0x18, stage.cams[k] as usize);
                    if k < 2 {
                        scene::PresetCam::Shot(file, 0, Some(n as f32))
                    } else {
                        scene::PresetCam::Shot(file, n, None)
                    }
                }
                None if p.camera == -2 => scene::PresetCam::Reset,
                None => scene::PresetCam::Keep,
            })
            .collect();
        let mut player = scene::Player {
            cmds,
            listener: a.listener.as_ref().map_or(vec![], |l| data.scene(l)),
            side: 0,
            roles: [a.role, 1 - a.role],
            casts,
            actors: states,
            cam: scene::Cam::default(),
            follow: None,
            orbit_fov: 45.0, // the orbit camera's default (docs/scene-opcodes.md)
            preset: a.preset,
            preset_cams,
            cam_anims,
            motion_table: int_table(&data.file(MOTION_TABLE), 12),
            cam_table: int_table(&data.file(CAMERA_TABLE), 12),
            face_tables: FACE_TABLES.map(|id| int_table(&data.file(id), 12)),
            cams: HashMap::new(),
            tasks: vec![],
            lip: a
                .lip
                .as_ref()
                .map(|l| data.lip(a.chars[0].split(':').next().unwrap(), l)),
            voice_t0: None,
            voice: a.voice,
            sounds: vec![],
            movie: a.line_movie,
            movie_t0: None,
            rand: [a.seed, a.seed >> 16],
            picked: false,
            random_cats: RANDOM_CATS.map(|id| int_table(&data.file(id), 12)),
            random_rows: a.random_rows,
            randoms: vec![],
            stage_visible: true,
            updates: 0,
            layout_at: 0,
            layout_t: 0,
            stage_turn: None,
            sprites: vec![],
            sprite_tables: [
                int_table(&data.file(SPRITE_CHAR_TABLE), 12),
                int_table(&data.file(SPRITE_STAGE_TABLE), 16),
            ],
            stage: s,
            particles: vec![],
            bone_cams: vec![],
            replies: data.replies(),
            mashes: 0,
        };

        // camera: --camera FILE:SHOT[:anchor], else the preset's stage camera
        let load = |id| data.file(id);
        let mut anchor = Mat4::IDENTITY;
        match &a.camera {
            Some(c) => {
                let f: Vec<&str> = c.split(':').collect();
                let file = data.id(&format!("rom/camera/{}.amc", f[0]));
                player.start_camera(file, (f[1].parse().unwrap(), 0, 0.0, None), &load);
                if let Some(i) = f.get(2) {
                    anchor = player.actors[i.parse::<usize>().unwrap()].world;
                }
            }
            None => player.preset_camera(0, &load),
        }
        player.step(-1, &load); // setup pass
        let first = if scene_mode { a.start as i32 } else { 0 };
        Scene {
            actors,
            stage,
            stage_models,
            part_motions,
            parts: vec![],
            layout: a.layout,
            player,
            motions: HashMap::new(),
            ambient: {
                let t = data.file(LIGHT_TABLE);
                let o = 4 + 0x118 * 2 * s; // shortcut: the first record of the stage's pair (both are equal)
                Vec3::new(t[o + 4] as f32, t[o + 5] as f32, t[o + 6] as f32) / 255.0
            },
            sdm,
            anchor,
            raw_cam: a.raw_cam,
            now: -1,
            first,
            sprite_rows: int_table(&data.file(SPRITE_FILES), 3),
            sprite_files: HashMap::new(),
            particle_rows: int_table(&data.file(PARTICLE_FILES), 7),
            movie: None,
        }
    }

    /// The sprites on screen at frame f, one item per quad, in clip space. A sprite file and its textures load
    /// the first time it shows.
    fn sprites(&mut self, data: &Data, r: &mut render::Renderer, f: i32) -> Vec<SpriteDraw> {
        let mut out = vec![];
        for s in &self.player.sprites {
            let Some(row) = self.sprite_rows.get(s.res) else {
                continue;
            };
            let (ama, sizes) = self.sprite_files.entry(s.res).or_insert_with(|| {
                let texs = textures(&data.file(data.registry.get(10, row[1] as usize)));
                r.add_sprite_textures(SPRITE_SET + s.res, &texs);
                let ama = sprite::Ama(data.file(data.registry.get(9, row[0] as usize)));
                (ama, texs.iter().map(|(&k, v)| (k, (v.0, v.1))).collect())
            });
            let (set, t) = (SPRITE_SET + s.res, s.time(f));
            if s.meter {
                // the meter (0x60B4C -> FUN_00060bec), its anims still images placed by the file: resource 134 (KRN's
                // cho_krn04_white) shows anim min(mashes / 3, 6) alone, none under 3; any other shows anims 0 to
                // min(mashes / 6, 4) - 1 (KYM's cho_kym05_sawaru). Read from the code; in 2 of 246 class B commands
                let n = self.player.mashes as usize;
                let anims: Vec<usize> = if s.res == 134 {
                    (1..=(n / 3).min(6)).last().into_iter().collect()
                } else {
                    (0..(n / 6).min(4)).collect()
                };
                for anim in anims {
                    sprite_draws(ama, sizes, set, anim, 0.0, s.layer, [0.0; 2], &mut out);
                }
                continue;
            }
            sprite_draws(ama, sizes, set, s.anim, t, s.layer, [0.0; 2], &mut out);
        }
        // the scene's movie at its own rate from MOVIE_START, over the whole screen at the movie player's priority
        // (11, `FUN_0000fbcc`: over the stage and the characters, under the HUD); nothing once it has ended
        // (`FUN_0000ff10` draws only while it plays)
        let (Some(t0), Some(id)) = (self.player.movie_t0, self.player.movie) else {
            return out;
        };
        if self.movie.as_ref().is_none_or(|m| m.0 != t0) {
            // read without keeping it (`Data::file` keeps every file for the run)
            let pmf = data.rom.file(&data.iso, id).unwrap_or_default();
            self.movie = movie::Movie::new(&pmf).map(|m| (t0, m));
        }
        if let Some((_, m)) = &mut self.movie {
            let due = ((f - t0).max(0) as f64 / 30.0 * movie::FPS) as u32;
            if let Some(rgba) = m.up_to(due) {
                let texs = HashMap::from([(0, (m.width, m.height, rgba))]);
                r.add_sprite_textures(MOVIE_SET + 1, &texs);
            }
            if !m.ended {
                out.push(screen_quad(MOVIE_SET + 1, 11));
            }
        }
        out
    }

    /// The clear colour of the last stage preset set (stage +0x59B8 keeps it), which shows alone while no scene
    /// is loaded.
    fn clear(&self) -> SpriteDraw {
        let [r, g, b] = self.stage.presets[self.player.preset].clear.map(|c| c as f32 / 255.0);
        screen_fill([r, g, b, 1.0])
    }

    fn current_layout(&self) -> usize {
        self.layout
            .unwrap_or(self.stage.presets[self.player.preset].layout)
    }

    /// A stage part's motion, if it has one, and the frame it stands at.
    fn part_motion(&self, part: usize) -> Option<(&Motion, u32)> {
        let m = self.part_motions.get(part)?.as_ref()?;
        Some((m, self.stage.parts[part].frame(m.frames, self.player.layout_at, self.player.layout_t)))
    }

    /// The layout's shown parts in file order, as the game draws them (FUN_0002cb64): posed by their motions, the world
    /// parts turned by the stage's yaw, the camera-attached ones (skies, far backdrops; in 15 of the 16 stages, test
    /// 82) placed at the camera, those with a mode turned to it, and the textures of materials with effect 6 moved by
    /// the placement's scroll (FUN_000d8288).
    fn stage_parts(&self) -> Vec<Part> {
        let (cam, yaw) = (self.camera(self.now), scene::stage_yaw(self.player.stage_turn, self.now));
        // one step a drawn frame, hidden parts too
        let drawn = (self.player.updates - self.player.layout_at) as f32;
        let mut parts = vec![];
        for p in self.stage.layouts[self.current_layout()].iter().filter(|p| p.shown) {
            // a part or model index past the lists (a malformed file) is skipped
            let Some(model) = (self.stage.parts.get(p.part)).and_then(|s| self.stage_models.get(s.model)) else {
                continue;
            };
            let m = placement_matrix(p, &cam, yaw);
            let motion = self.part_motion(p.part);
            let pose = motion.map_or(vec![], |(m, f)| m.sample(&model.names, f as f32));
            let mut draws = vertices(model, m, &pose, None, &[]);
            let [du, dv] = p.scroll.map(|d| (d * drawn).fract());
            for (verts, ..) in draws.iter_mut().filter(|d| d.2 >> 22 & 15 == 6) {
                verts.iter_mut().for_each(|v| v.uv = [v.uv[0] + du, v.uv[1] + dv]);
            }
            parts.extend(draws);
        }
        // the transparent pass draws the farthest first, by each material's middle (FUN_000d7fbc, FUN_000d7c9c)
        parts.sort_by_key(|p| match p.2 >> 31 {
            0 => 0,
            _ => -((p.4 - cam.eye).length() * 1000.0) as i32,
        });
        parts
    }

    /// Runs the scene up to frame f and loads what that frame shows. A window that was not drawn for long (the PC
    /// slept) skips most of what it missed: `LATE` frames past END only loops are left.
    /// shortcut: a damaged scene that costs more than 33 ms a frame still falls behind, move the clock on if one does
    fn advance_to(&mut self, data: &Data, f: i32) {
        // the window redraws faster than the scene steps
        if self.now >= f {
            return;
        }
        const LATE: i32 = 3000;
        let settled = self.player.length() + LATE;
        while self.now < f {
            if self.now > settled {
                self.now = self.now.max(f - LATE);
            }
            self.now += 1;
            self.player.step(self.now, &|id| data.file(id));
            // a shown part's motion plays its tone on the tone's frame (FUN_000262d8)
            if self.player.stage_visible {
                for p in self.stage.layouts[self.current_layout()].iter().filter(|p| p.shown) {
                    if let Some((m, at)) = self.part_motion(p.part)
                        && m.frames > 1
                        && let Some((id, frame)) = self.stage.parts[p.part].tone
                        && at == frame
                    {
                        // once, however many frames a late window runs
                        let tone = scene::Sound::Se { chr: None, id };
                        let sounds = &mut self.player.sounds;
                        if sounds.len() < scene::MANY && !sounds.contains(&tone) {
                            sounds.push(tone);
                        }
                    }
                }
            }
            // a new bone command's motion may be replaced already (scene::Bone::then)
            let bones = (self.player.bone_cams.iter().map(|c| &c.bone))
                .chain(self.player.particles.iter().filter_map(|p| p.bone.as_ref()));
            for play in (self.player.actors.iter().map(|a| &a.play)).chain(bones.map(|b| &b.then.1)) {
                // the playing motion and the ones it is still fading from
                let mut p = play.as_ref();
                while let Some(play) = p {
                    self.motions
                        .entry(play.file)
                        .or_insert_with(|| Motion::parse(&data.file(play.file)));
                    p = play.from.as_deref();
                }
            }
            self.on_bones(data);
            // FUN_0005ff10: from the face's point at the task's start, the target moves 1/16 of the way a frame
            // (DAT_00177810 = 16.0). The row's offset (+0x34..+0x3C) is 0 in every file
            for n in 0..self.player.randoms.len() {
                let r = &self.player.randoms[n];
                if r.lock && let Some(p) = self.face(r.side, self.now - 1) {
                    let at = if self.now > r.t0 { r.at + (p - r.at) / 16.0 } else { p };
                    self.player.randoms[n].at = at;
                    self.player.aim(self.now, at);
                }
            }
        }
        // MOVIE_START and STAGE_PARTS_VISIBLE hide the layout's parts (FUN_0002c4b0)
        self.parts = if self.player.stage_visible { self.stage_parts() } else { vec![] };
    }

    /// The bone cameras, and the particles' places and update, after the frame's commands. An effect updates first on
    /// its command's frame. Commands and scene tasks run before the characters' update (exec priorities 4 and 5), so
    /// they read a bone in the frame before's pose, or in the start pose of a motion that an earlier command of the
    /// same frame started (FUN_0002649c; `Play::frame` gives it for f - 1).
    /// shortcut: the setup pass's (frame -1) run with frame 0's
    fn on_bones(&mut self, data: &Data) {
        let f = self.now;
        let mut cams = std::mem::take(&mut self.player.bone_cams);
        cams.retain_mut(|c| {
            let at = self.bone_point(&c.bone, c.t0 == f, f - 1);
            match &mut self.player.cam {
                scene::Cam::Fixed(cam) => {
                    let on = c.step(f, at, cam);
                    *cam = cam.stored();
                    on
                }
                _ => false,
            }
        });
        self.player.bone_cams = cams;
        let mut particles = std::mem::take(&mut self.player.particles);
        particles.retain_mut(|p| {
            let Some(row) = self.particle_rows.get(p.res) else {
                return false;
            };
            if let Some(b) = p.bone.as_ref().filter(|_| p.follow || p.fx.is_none()) {
                p.origin = self.bone_point(b, p.fx.is_none(), f - 1);
            }
            let fx = p.fx.get_or_insert_with(|| {
                let ame = data.file(data.registry.get(11, row[0] as usize));
                particle::Effect::new(ame, 0x9E37_79B9 ^ p.res as u32)
            });
            if p.mash {
                fx.scale = [1.0, 1.5, 2.0, 2.5][(self.player.mashes as usize / 6).min(3)]; // 0x177778
            }
            fx.update();
            !fx.over()
        });
        self.player.particles = particles;
    }

    /// A bone command's point in scene frame f's pose; its `first` read takes the character as the command found it.
    fn bone_point(&self, b: &scene::Bone, first: bool, f: i32) -> Vec3 {
        let (world, play) = &b.then;
        b.point(if first {
            self.slot(b.side, b.slot, f, *world, play)
        } else {
            self.bone(b.side, b.slot, f)
        })
    }

    /// The matrix of a character's attach slot in scene frame f's pose (FUN_00028638); identity without its node.
    fn bone(&self, s: usize, slot: usize, f: i32) -> Mat4 {
        let a = &self.player.actors[s];
        self.slot(s, slot, f, a.world, &a.play)
    }

    fn slot(&self, s: usize, slot: usize, f: i32, world: Mat4, play: &Option<scene::Play>) -> Mat4 {
        let model = &self.actors[s].model;
        attach(model, &self.nodes(model, play, f), world, slot)
    }

    /// The nodes of a model at scene frame f of `play`, in the model's space.
    fn nodes(&self, model: &Model, play: &Option<scene::Play>, f: i32) -> Vec<Mat4> {
        let pose = play
            .as_ref()
            .map(|p| self.pose(model, p, f))
            .unwrap_or_default();
        model.pose(&pose).0
    }

    /// The hair shadows: each volume's back faces, then its front faces, and each character's ball. A hidden
    /// character has no volumes, but keeps its ball (FUN_000289cc).
    /// shortcut: poses both characters a second time (0.2 ms a frame); share the nodes with `posed` if that ever shows
    fn hair_shadows(&self, f: i32) -> Vec<Posed> {
        let mut out = Vec::new();
        for (a, s) in self.actors.iter().zip(&self.player.actors) {
            let nodes = self.nodes(&a.model, &s.play, f);
            for (slot, volume) in a.volumes.iter().filter(|_| s.visible) {
                let at = attach(&a.model, &nodes, s.world, *slot);
                for (v, t, fl, bl, _) in vertices(volume, at, &[], None, &[]) {
                    out.push((v.clone(), t, fl, bl, 0, None, Stencil::Back));
                    out.push((v, t, fl, bl, 0, None, Stencil::Front));
                }
            }
            let mut ball = a.ball.clone();
            let at = attach(&a.model, &nodes, s.world, 0);
            (ball.iter_mut()).for_each(|v| v.pos = at.transform_point3(v.pos.into()).into());
            out.push((ball, -1, 0x3023, 0x32, 0, None, Stencil::Shadow));
        }
        out
    }

    /// Where a character's face is at scene frame f: attach slot 0 (`_EYE`).
    fn face(&self, s: usize, f: i32) -> Option<Vec3> {
        self.actors[s].model.parts[0]?;
        Some(self.bone(s, 0, f).w_axis.truncate())
    }

    /// The characters swap list sides, with their models and shade maps.
    fn swap(&mut self) {
        self.player.swap();
        self.actors.swap(0, 1);
        self.sdm.swap(0, 1);
    }

    fn camera(&self, f: i32) -> CameraState {
        self.raw_cam.unwrap_or_else(|| {
            let c = self.player.camera(f);
            CameraState {
                eye: self.anchor.transform_point3(c.eye),
                target: self.anchor.transform_point3(c.target),
                ..c
            }
        })
    }

    fn view(&self, f: i32) -> Mat4 {
        let cam = self.camera(f);
        let fwd = (cam.target - cam.eye).normalize();
        // the GE view turns by Rz(-roll) (FUN_000d5d14); turning up about fwd by -roll matched a game frame of a
        // rolled shot, +roll did not (KYM scene 114 frame 54, test 90)
        let up = glam::Quat::from_axis_angle(fwd, -cam.roll) * Vec3::Y;
        glam::camera::rh::view::look_at_mat4(cam.eye, cam.target, up)
    }

    fn view_proj(&self, f: i32) -> Mat4 {
        // the FOV is vertical (checked against a game frame, docs/engine.md)
        glam::camera::rh::proj::directx::perspective(
            self.camera(f).fov,
            PSP_W as f32 / PSP_H as f32,
            1.0,
            5000.0,
        ) * self.view(f)
    }

    fn frame<'a>(
        &'a self,
        f: i32,
        posed: &'a [Posed],
        sprites: &'a [SpriteDraw],
    ) -> render::Frame<'a> {
        let p = &self.stage.presets[self.player.preset];
        let mut items: Vec<render::Item> = (self.parts.iter())
            .map(|(v, t, fl, bl, _)| render::Item {
                verts: v,
                texture: (*t >= 0).then_some((0, *t)),
                flags: *fl,
                additive: *bl == ADDITIVE,
                shade_map: false,
                layer: None,
                flash: [0.0; 4],
                stencil: Stencil::Off,
            })
            .collect();
        for (v, t, fl, bl, set, shade, stencil) in posed {
            items.push(render::Item {
                verts: v,
                texture: (*t >= 0).then_some((*set, *t)),
                flags: *fl,
                additive: *bl == ADDITIVE,
                shade_map: false,
                layer: None,
                flash: [0.0; 4],
                stencil: *stencil,
            });
            if let Some(key) = shade {
                items.push(render::Item {
                    verts: v,
                    texture: Some(*key),
                    flags: *fl,
                    additive: false,
                    shade_map: true,
                    layer: None,
                    flash: [0.0; 4],
                    stencil: Stencil::Off,
                });
            }
        }
        for (v, tex, additive, layer, flash) in sprites {
            items.push(render::Item {
                verts: v,
                texture: *tex,
                flags: 1 << 31 | 1 << 5, // blended, without depth writes
                additive: *additive,
                shade_map: false,
                layer: Some(*layer),
                flash: *flash,
                stencil: Stencil::Off,
            });
        }
        // light 0 = minus the camera's forward vector (FUN_0000e440, FUN_000e3528)
        let cam = self.camera(f);
        render::Frame {
            view_proj: self.view_proj(f),
            clear: p.clear,
            fog: Some((p.fog.0, p.fog.1, p.fog_color)),
            light: (cam.eye - cam.target).normalize(),
            items,
        }
    }

    /// A character's pose at scene frame f. During a cross-fade (FUN_000e5134) each motion update moves every
    /// node from the last shown pose towards the new motion's frame by steps / (blend - 1).
    fn pose(&self, model: &Model, p: &scene::Play, f: i32) -> Vec<NodePose> {
        let m = &self.motions[&p.file];
        match (p.fade_steps(f), &p.from) {
            (Some(k), Some(prev)) => {
                let mut out = self.pose(model, prev, p.t0 - 1);
                for i in 1..=k {
                    let next = m.sample(&model.names, p.frame(p.t0 + i - 1, m.frames));
                    out = blend_pose(&model.nodes, &out, &next, i as f32 / (p.blend - 1.0));
                }
                out
            }
            _ => m.sample(&model.names, p.frame(f, m.frames)),
        }
    }

    /// The characters' draws, then the particles' (draw priority 6, after the characters' 5) and the hair shadows'.
    fn posed(&self, f: i32) -> Vec<Posed> {
        let view = self.view(f);
        let particles = (self.player.particles.iter())
            .flat_map(|p| p.fx.iter().flat_map(move |fx| fx.draws(view, p.origin)))
            .map(|(v, t, fl, bl)| (v, t, fl, bl, PARTICLE_SET, None, Stencil::Off));
        self.actors
            .iter()
            .zip(&self.player.actors)
            .zip(&self.sdm)
            .filter(|((_, s), _)| s.visible)
            .flat_map(|((a, s), shade)| {
                let pose = s
                    .play
                    .as_ref()
                    .map(|p| self.pose(&a.model, p, f))
                    .unwrap_or_default();
                // face parts in the face-key numbering -> nodes (_LHAND, _RHAND, _FACE and _EYE, _THIN)
                let parts = &a.model.parts;
                let slots: Vec<(usize, i32)> = [(3, 0), (4, 1), (1, 2), (0, 2), (2, 3)]
                    .iter()
                    .filter_map(|&(node, k)| Some((parts[node]?, s.face[k])))
                    .collect();
                let mut draws = vertices(&a.model, s.world, &pose, Some(self.ambient), &slots);
                let ([du, dv], mut shade) = (s.pupils, *shade);
                for (verts, ..) in draws.iter_mut().filter(|d| d.2 >> 22 & 15 == 6) {
                    verts.iter_mut().for_each(|v| v.uv = [v.uv[0] + du, v.uv[1] + dv]);
                }
                // a tinted character is drawn once, in one colour, without the shade map (FUN_00026204, mode 2)
                if let Some(([r, g, b], _)) = s.tint {
                    shade = None;
                    for (verts, tex, ..) in &mut draws {
                        *tex = -1;
                        verts.iter_mut().for_each(|v| v.col = [r, g, b, 1.0]);
                    }
                }
                (draws.into_iter())
                    .map(move |(v, t, fl, bl, _)| (v, t, fl, bl, a.tex_set, shade, Stencil::Off))
            })
            .chain(particles)
            .chain(self.hair_shadows(f))
            .collect()
    }
}

/// Animation `anim` of a sprite file at time t as clip-space quads with draw priority `layer`, moved by `at`
/// pixels; `set` is the file's texture set in the renderer.
#[allow(clippy::too_many_arguments)]
fn sprite_draws(
    ama: &sprite::Ama,
    sizes: &HashMap<i32, (u32, u32)>,
    set: usize,
    anim: usize,
    t: f32,
    layer: i32,
    at: [f32; 2],
    out: &mut Vec<SpriteDraw>,
) {
    for q in ama.quads(anim, t) {
        let size = sizes.get(&q.tex).map(|&(w, h)| (w as f32, h as f32));
        let [u0, v0, u1, v1] = q.uv;
        let uvs = [[u0, v0], [u0, v1], [u1, v0], [u1, v1]];
        // the PSP screen (480 x 272, y down) -> clip space
        let vert = |k: usize| Vertex {
            pos: [
                (q.corners[k][0] + at[0]) / 240.0 - 1.0,
                1.0 - (q.corners[k][1] + at[1]) / 136.0,
                0.0,
            ],
            nrm: [0.0; 3],
            uv: size.map_or([0.0; 2], |(w, h)| [uvs[k][0] / w, uvs[k][1] / h]),
            col: q.col,
        };
        out.push((
            [0, 1, 2, 2, 1, 3].map(vert).to_vec(),
            size.map(|_| (set, if q.clamp { q.tex } else { q.tex | render::REPEAT })),
            q.additive,
            layer,
            q.flash,
        ));
    }
}

/// The battle screen's sprite files, loaded the first time they show, and the text font with each text's texture.
#[derive(Default)]
struct Hud {
    files: HashMap<u32, SpriteFile>,
    font: Option<pgf::Font>,
    /// per text and direction (vertical or not)
    texts: HashMap<(String, bool), TextTex>,
}

/// A text's texture set, its size, and the point `at` places.
type TextTex = (usize, usize, usize, [f32; 2]);

/// Draw priority of the battle screen (FUN_00006d2c), and its texture sets: this + the `.ama` file ID; texts get
/// TEXT_SET + n.
const HUD_LAYER: i32 = 13;
/// The texture sets of a movie's frame: the window's (`window::Playing`), a scene's
const MOVIE_SET: usize = 300_000;

/// A sprite of texture `set`'s texture 0 over the whole screen, at `layer`.
fn screen_quad(set: usize, layer: i32) -> SpriteDraw {
    let vert = |x: f32, y: f32| Vertex {
        pos: [x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0],
        nrm: [0.0; 3],
        uv: [x, y],
        col: [1.0; 4],
    };
    let q = [vert(0.0, 0.0), vert(0.0, 1.0), vert(1.0, 0.0), vert(1.0, 1.0)];
    let v = [0, 1, 2, 2, 1, 3].map(|k| q[k]).to_vec();
    (v, Some((set, 0)), false, layer, [0.0; 4])
}

/// The whole screen in one colour, over the scene or the page.
fn screen_fill(col: [f32; 4]) -> SpriteDraw {
    let vert = |x: f32, y: f32| Vertex {
        pos: [x / 240.0 - 1.0, 1.0 - y / 136.0, 0.0],
        nrm: [0.0; 3],
        uv: [0.0; 2],
        col,
    };
    let q = [vert(0.0, 0.0), vert(0.0, 272.0), vert(480.0, 0.0), vert(480.0, 272.0)];
    ([0, 1, 2, 2, 1, 3].map(|k| q[k]).to_vec(), None, false, HUD_LAYER, [0.0; 4])
}
const HUD_SET: usize = 100_000;
const TEXT_SET: usize = 200_000;
/// The subtitle (FUN_00037264): size 20, centred at x 240, its line box's bottom at y 268. Text is drawn at size / 24
/// of the font's pixels (fitted to a game frame: 0.83).
const SUBTITLE_SIZE: f32 = 20.0;
const SUBTITLE_AT: [f32; 2] = [240.0, 268.0];
/// The front card's text (FUN_00075444), written vertically at size 13: scaled 13 / 20 by the font's column width
/// (`pgf::Font::scale_box`), as a game frame fits.
const CARD_TEXT_SIZE: f32 = 13.0;

impl Hud {
    fn load(&mut self, data: &Data, r: &mut render::Renderer, id: u32) {
        self.files.entry(id).or_insert_with(|| {
            let texs = textures(&data.file(id + 1));
            r.add_sprite_textures(HUD_SET + id as usize, &texs);
            let sizes = texs.iter().map(|(&k, v)| (k, (v.0, v.1))).collect();
            (sprite::Ama(data.file(id)), sizes)
        });
    }

    /// A text's quads, white, `size` high: a line centred on x with its line box's bottom at y, or (`vertical`) a
    /// column centred on x with its top at y. The `outline` is the text in black one screen pixel left, right, up and
    /// down, blended under it (`FUN_0002dc70`).
    #[allow(clippy::too_many_arguments)]
    fn text(
        &mut self,
        data: &Data,
        r: &mut render::Renderer,
        text: &str,
        vertical: bool,
        outline: bool,
        size: f32,
        at: [f32; 2],
        out: &mut Vec<SpriteDraw>,
    ) {
        let font = self
            .font
            .get_or_insert_with(|| pgf::Font::parse(data.font.clone()));
        let s = size / font.scale_box(vertical);
        let n = self.texts.len();
        let key = (text.to_string(), vertical);
        let &mut (set, w, h, [ax, ay]) = self.texts.entry(key).or_insert_with(|| {
            // the point `at` places: the column's top centre, or the line's centre on its baseline
            let (rgba, w, h, p) = if vertical {
                let (rgba, w, h, [x, y]) = font.column(text);
                (rgba, w, h, [x as f32, y as f32])
            } else {
                // centred on its advances, which start at the line's 2-pixel pad
                let (rgba, w, h, base) = font.line(text);
                (rgba, w, h, [2.0 + font.advance(text) / 2.0, base as f32])
            };
            let texs = HashMap::from([(0, (w as u32, h as u32, rgba))]);
            r.add_sprite_textures(TEXT_SET + n, &texs);
            (TEXT_SET + n, w, h, p)
        });
        let y = if vertical {
            at[1].floor()
        } else {
            // the baseline falls on a whole pixel (measured on four texts against the game, test 102)
            (at[1] - size + font.ascender as f32 / 64.0 * s).floor()
        };
        // a column's glyphs too: their cells' left edge (measured on a card's text, test 102)
        let x = if vertical { (at[0] - size / 2.0).floor() + size / 2.0 } else { at[0] };
        let (x0, y0) = (x - ax * s, y - ay * s);
        let (w, h) = (w as f32 * s, h as f32 * s);
        let passes = [(-1.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, -1.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)];
        for (dx, dy, c) in passes.into_iter().skip(if outline { 0 } else { 4 }) {
            let vert = |x: f32, y: f32, u: f32, v: f32| Vertex {
                pos: [(x0 + dx + x) / 240.0 - 1.0, 1.0 - (y0 + dy + y) / 136.0, 0.0],
                nrm: [0.0; 3],
                uv: [u, v],
                col: [c, c, c, 1.0],
            };
            let q = [vert(0.0, 0.0, 0.0, 0.0), vert(0.0, h, 0.0, 1.0), vert(w, 0.0, 1.0, 0.0), vert(w, h, 1.0, 1.0)];
            let v = [0, 1, 2, 2, 1, 3].map(|k| q[k]).to_vec();
            out.push((v, Some((set, 0)), false, HUD_LAYER, [0.0; 4]));
        }
    }

    /// The battle screen's sprites, with `subtitle` as the playing line's text and `cards` as the front card's and,
    /// during a turn of the hand, the old front card's.
    fn draws(
        &mut self,
        data: &Data,
        r: &mut render::Renderer,
        v: &hud::View,
        subtitle: &str,
        cards: [&str; 2],
    ) -> Vec<SpriteDraw> {
        // the anchors' files first, so the anchor lookup only reads
        for id in hud::anchors(v) {
            self.load(data, r, id);
        }
        let items = hud::items(v, |id, anim, t, node| {
            let ama = &self.files[&id].0;
            node.map_or_else(
                || ama.root_pos(anim, t),
                |n| ama.node_pos(anim, t, n).unwrap_or_default(),
            )
        });
        let mut out = vec![];
        for it in items {
            // a page's rows stack up from the line box's bottom, left-aligned in a block centred on x 240 (test 92);
            // a card's columns go right to left, centred
            if it.file == hud::SUBTITLE {
                if subtitle.is_empty() {
                    continue;
                }
                let font = self
                    .font
                    .get_or_insert_with(|| pgf::Font::parse(data.font.clone()));
                let s = SUBTITLE_SIZE / font.scale_box(false);
                // row to row: size + 2 + 8s (FUN_00024088, as the menus' texts), 28.7 at size 20; game frames show
                // 29 (test 92)
                let pitch = SUBTITLE_SIZE + 2.0 + 8.0 * s;
                let rows: Vec<(&str, f32)> = subtitle.split('\n').map(|row| (row, font.advance(row) * s)).collect();
                let left = SUBTITLE_AT[0] - rows.iter().fold(0.0f32, |a, &(_, w)| a.max(w)) / 2.0;
                for (k, &(row, w)) in rows.iter().rev().enumerate() {
                    let at = [left + w / 2.0, SUBTITLE_AT[1] - k as f32 * pitch];
                    self.text(data, r, row, false, true, SUBTITLE_SIZE, at, &mut out);
                }
                continue;
            }
            if it.file == hud::CARD_TEXT {
                let col = hud::card_column(cards.get(it.anim).copied().unwrap_or(""));
                let n = out.len();
                self.text(data, r, &col, true, false, CARD_TEXT_SIZE, it.at, &mut out);
                // the item's frame is the text's opacity (hud::Item)
                for d in &mut out[n..] {
                    for v in &mut d.0 {
                        v.col[3] = it.frame;
                    }
                }
                continue;
            }
            self.load(data, r, it.file);
            let (ama, sizes) = &self.files[&it.file];
            let set = HUD_SET + it.file as usize;
            sprite_draws(
                ama, sizes, set, it.anim, it.frame, HUD_LAYER, it.at, &mut out,
            );
        }
        out
    }
}

fn gpu() -> (wgpu::Device, wgpu::Queue) {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .expect("no GPU adapter");
    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        .expect("no GPU device")
}

/// Appends a line to the file KAMIMASHITA_STATUS names, if set: the start test reads it, as it cannot read the
/// console of a program started like a double-click.
fn status(line: &str) {
    use std::io::Write;
    let Some(path) = std::env::var_os("KAMIMASHITA_STATUS") else {
        return;
    };
    let f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path);
    if let Ok(mut f) = f {
        let _ = writeln!(f, "{line}");
    }
}

fn main() {
    if std::env::args().len() == 1 {
        // started with no options (double-clicked): keep an error on screen until Enter
        let report = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            report(info);
            status(&format!("error: {info}"));
            if std::thread::current().name() == Some("main") {
                eprintln!("Press Enter to close.");
                let _ = std::io::stdin().read_line(&mut String::new());
            }
        }));
    }
    let mut a = args();
    // kept for the whole run: the window's battle threads read it
    let data: &'static Data = Box::leak(Box::new(Data::load(&a.iso, a.eboot.as_deref())));
    a.menu |= std::env::args().len() == 1;
    if a.menu {
        if a.out_given {
            window::write(a, data, None);
        } else {
            window::run(a, data, None);
        }
        return;
    }
    if let Some([x, y, z]) = a.movie {
        render_movie(&a, data, x, y, z);
        return;
    }
    if let Some(b) = a.battle.clone() {
        if a.window && a.out_given {
            return window::write(a, data, Some(&b));
        }
        if a.window {
            let live = window::start(&a, data, &b);
            window::run(a, data, Some(live));
            return;
        }
        let mut shown = vec![];
        let mut me = battle::Auto(std::mem::take(&mut a.picks));
        let (setup, ..) = data.battle(&b, a.seed, &mut me, &mut |side, line, m, banner, input, cut| {
            shown.push((side, line, m, banner, input, cut))
        });
        if a.out_given {
            render_battle(&mut a, data, &setup, &shown);
        }
        return;
    }
    if let Some(l) = a.line.clone() {
        (a.scene, a.lip) = {
            // a --char may carry a model after a colon (KYM:M00)
            let other = a.chars.get(1).and_then(|c| c.split(':').next()).map(str::to_uppercase);
            let (scene, lip, rows, voice, movie, listener) = data.talk_line(&l, a.stage, other.as_deref());
            (a.random_rows, a.voice, a.line_movie, a.listener) = (rows, voice, movie, listener);
            (Some(scene), lip)
        };
    }
    if a.window {
        window::run(a, data, None);
        return;
    }
    let (device, queue) = gpu();
    let mut r = render::Renderer::new(device, queue, wgpu::TextureFormat::Rgba8Unorm);
    let mut scene = Scene::build(&a, data, &mut r);
    let frames = a.frames.unwrap_or(if a.scene.is_some() {
        (scene.player.length() - scene.first + 1).max(1) as u32
    } else {
        1
    });
    let name = |f| format!("frame_{f:04}");
    let heard = write_frames(
        &a,
        data,
        &mut r,
        &mut scene,
        frames,
        0,
        name,
        &mut |_, _| vec![],
    );
    write_audio(&a, data, heard, &[], frames);
    println!("{frames} frames -> {}", a.out);
}

/// The size of --out's pictures.
fn out_size(scale: u32) -> (u32, u32) {
    let (w, h) = (PSP_W * scale, PSP_H * scale);
    assert!(
        w * 4 % 256 == 0,
        "--scale must make the width a multiple of 64 (use an even scale)"
    );
    (w, h)
}

/// Renders `frames` frames of a scene from its first to `a.out`, each as `name(scene frame)`.png, with `overlay`'s
/// sprites for each frame index on top. Returns the sounds started, with the index of the frame they start on.
#[allow(clippy::too_many_arguments)]
fn write_frames(
    a: &Args,
    data: &Data,
    r: &mut render::Renderer,
    scene: &mut Scene,
    frames: u32,
    lead: u32,
    name: impl Fn(i32) -> String,
    overlay: &mut dyn FnMut(&mut render::Renderer, u32) -> Vec<SpriteDraw>,
) -> Vec<(u32, scene::Sound)> {
    let mut heard = vec![];
    std::fs::create_dir_all(&a.out).unwrap();
    let (w, h) = out_size(a.scale);
    // the first `lead` frames show the scene's frame 0 (under the round's title), its sounds held back
    for i in 0..frames as i32 {
        let f = scene.first + (i - lead as i32).max(0);
        scene.advance_to(data, f);
        if i >= lead as i32 {
            heard.extend(scene.player.sounds.drain(..).map(|s| (i as u32, s)));
        }
        let posed = scene.posed(f);
        let mut sprites = scene.sprites(data, r, f);
        sprites.extend(overlay(r, i as u32));
        let rgba = r.draw_to_image(&scene.frame(f, &posed, &sprites), w, h);
        let path = format!("{}/{}.png", a.out, name(scene.first + i));
        image::save_buffer(&path, &rgba, w, h, image::ColorType::Rgba8).unwrap();
    }
    heard
}

/// --movie A,B,C: the movie FUN_0007a784(A, B, C) plays, its frames to `a.out`/frame_NNNNN.png (--frames caps them)
/// and its sound to `a.out`/audio.wav.
fn render_movie(a: &Args, data: &Data, x: usize, y: usize, z: usize) {
    let (id, sound) = data.registry.movie(x, y, z).expect("no movie in that row");
    let mut m = movie::Movie::new(&data.ex(id)).expect("not a PSMF movie");
    std::fs::create_dir_all(&a.out).unwrap();
    let mut n = 0;
    while n < a.frames.unwrap_or(u32::MAX)
        && let Some(rgba) = m.frame()
    {
        let path = format!("{}/frame_{n:05}.png", a.out);
        image::save_buffer(&path, &rgba, m.width, m.height, image::ColorType::Rgba8).unwrap();
        n += 1;
    }
    println!("movie ID{id:05}: {n} frames -> {}", a.out);
    if let Some(s) = sound.and_then(|s| audio::adx(&data.ex(s))) {
        let len = s.samples.len().min((n as f64 / movie::FPS * s.rate as f64) as usize * s.channels);
        let wav = audio::wav(s.rate, s.channels as u16, &s.samples[..len]);
        std::fs::write(format!("{}/audio.wav", a.out), wav).unwrap();
        println!("sound ID{:05} -> {}/audio.wav", sound.unwrap(), a.out);
    }
}

/// `a.out`/audio.wav: the sounds mixed at their frames (30 per second), as long as the frames. `fades`: a sound's
/// index in `heard` and the frame it starts to fade out on.
fn write_audio(a: &Args, data: &Data, heard: Vec<(u32, scene::Sound)>, fades: &[(usize, u32)], frames: u32) {
    if heard.is_empty() {
        return;
    }
    let secs = |i: u32| i as f64 / 30.0;
    let fade = |k| fades.iter().find(|f| f.0 == k).map(|f| secs(f.1));
    let sounds: Vec<_> = heard.into_iter().enumerate().map(|(k, (i, s))| (secs(i), fade(k), s)).collect();
    let mixed = audio::mix(&sounds, frames as f64 / 30.0, |s| data.sound(s));
    std::fs::write(format!("{}/audio.wav", a.out), audio::wav(44100, 2, &mixed)).unwrap();
    println!("{} sounds -> {}/audio.wav", sounds.len(), a.out);
}

/// A scene `Data::battle` shows: side, talk line, meters, the card's banner, side 0's input and the frames it plays
/// when an interrupt or a CPU's decided press cuts it.
type BattleScene = (
    usize,
    usize,
    hud::Meters,
    Option<hud::Banner>,
    Option<battle::Input>,
    Option<(u32, bool)>,
);

/// --battle with --out: the match's scenes one after another in one frame sequence, as the battle shows them: the
/// round's start line, each card's line and the defender's reply (after a push of 300 or more), each combo line, the
/// round's loser's line.
/// The speaker is the scene's side 0 with its battle side as role (as the tutorial's TUB line 49 plays). The camera and
/// each character's last pose carry over from one scene to the next (`scene::Player::next_scene`), as the scenes that
/// set neither expect.
/// --frames caps the total.
/// Side 0's button prompts are drawn as the engine's own side 0 lands them (hud::Prompt::landed).
/// shortcut: the match's end is not drawn (phase 6: the winner's line and the result pages); models are the base ones,
/// not the setup's words 4 and 5; each scene's random numbers (player+0x38/+0x3C) come from --seed, not the game's
fn render_battle(a: &mut Args, data: &Data, s: &battle::Setup, shown: &[BattleScene]) {
    let (device, queue) = gpu();
    let mut r = render::Renderer::new(device, queue, wgpu::TextureFormat::Rgba8Unorm);
    let mut rng = battle::Rng(a.seed);
    let mut speaker = shown.first().map_or(0, |l| l.0);
    let (mut sc, mut n) = (battle_scene(a, data, s, speaker, &mut r), 0);
    // the BGM; registry category 29 is the stream list (FUN_00033198)
    let bgm = battle::bgm(s).map(|i| scene::Sound::File(data.registry.get(29, i)));
    let mut heard: Vec<(u32, scene::Sound)> = vec![];
    // the BGM playing (its index in `heard`), and the ones a round's end has faded out
    let (mut playing, mut fades) = (0, vec![]);
    let mut hud = Hud::default();
    let mut screen = hud::Shown::default();
    let mut round = 0;
    // the last scene's prompt and its frame count (hud::View::carried)
    let mut carried: Option<(hud::Prompt, f32)> = None;
    for (i, (side, line, meters, banner, input, cut)) in shown.iter().cloned().enumerate() {
        let next = shown.get(i + 1);
        let left = a.frames.map_or(u32::MAX, |f| f.saturating_sub(n));
        if left == 0 {
            break;
        }
        let (subtitle, page) = data.line_text(s.chr[side], line);
        let next_card = data.next_card_text(s, banner.as_ref());
        let starts = line == ROUND_START_LINE;
        let ends_round = battle::ends_round(s.chr[side], line);
        screen.set(meters, starts, banner.as_ref());
        screen.cut_at(cut.filter(|c| c.1).map(|c| c.0));
        if line == battle::NO_CARD_LINE {
            screen.no_card(side);
        }
        round += starts as usize;
        let clear = sc.clear();
        let over = start_line(&mut sc, data, s, &mut rng, &mut speaker, side, line);
        // the round card goes as the turn after the loser's line would come, and the match's last scene has no next
        let gap = match next {
            _ if ends_round => battle::SETTLE,
            Some(n) => battle::gap(s.chr, (side, line), (n.0, n.1), n.3.map_or(0, |b| b.combo)),
            None => 0,
        };
        // a race's widget starts with state 0xD, 2 updates after its scene is finished (7 of 7 logged, tests 97 and 98)
        let input = input.map(|i| i.starting_at(over + battle::SETTLE));
        // a race's scene lasts until its result has shown
        let race = input.clone().and_then(|p| hud::Prompt::landed(p).race_over());
        // a timed press decided by a key ends its scene 2 frames later (test 73)
        let ends = input.clone().and_then(|p| hud::Prompt::landed(p).ends());
        let lead = if starts { hud::LEAD as u32 } else { 0 };
        // an interrupt cuts the scene; else it plays on until the next one's frame 0
        let early = race.or(ends).map(|e| e as u32).or(cut.map(|c| c.0));
        let whole = lead + early.unwrap_or(over + gap);
        // the round's loser's line stays until the round card is over
        let whole = whole.max(if ends_round { hud::ROUND_END as u32 } else { 0 });
        let frames = whole.min(left);
        // meanwhile the last card's gain shows, and the subtitle goes
        let gain = (next.filter(|_| early.is_none() && gap > battle::TURN))
            .map(|n| (lead + over + battle::SETTLE, gain(meters.gauge, n.2.gauge, n.0, n.1)));
        let text_ends = match early {
            None if gap > battle::CHOICE => lead + over + battle::TURN,
            _ => whole - 1,
        };
        let combo_ends = (banner.filter(|_| early.is_none() && next.is_none_or(|n| n.3.is_none_or(|b| b.combo < 2))))
            .map(|b| (lead + over + battle::SETTLE, b));
        // the next line's card, its text and its next one's: its first parts show before its frame 0
        let coming = next.and_then(|n| {
            let text = data.line_text(s.chr[n.0], n.1).0;
            n.3.map(|b| (b, text, data.next_card_text(s, Some(&b))))
        });
        let buttons = next.and_then(|n| hud::Prompt::before(&n.4));
        let base = n;
        // FUN_00044614 state 2: the BGM fades out as the loser's line starts; each round starts it (FUN_00043398 step
        // 0xF), about as the HUD comes back
        if let Some(b) = bgm {
            if ends_round {
                fades.push((playing, base));
            } else if starts {
                playing = heard.len();
                heard.push((base + lead + 3, b));
            }
        }
        println!("  frames {base}-{}", base + frames - 1);
        let name = |f| format!("frame_{:05}", base + f as u32);
        // the battle screen over the scene, its bar and gauges moving to the scene's values, and its tones
        let mut screen_tones = vec![];
        let mut overlay = |r: &mut render::Renderer, i: u32| {
            let t = (base + i) as f32;
            if let Some((_, g)) = gain.filter(|g| g.0 == i) {
                screen.gauges(g);
            }
            if let Some((_, b)) = combo_ends.filter(|c| c.0 == i) {
                screen.end_combo(&b);
            }
            if let Some(n) = next.filter(|_| early.is_none()) {
                if i == lead + over + battle::SETTLE {
                    screen.line_over((side, line));
                }
                if i == lead + over + battle::TURN {
                    let loser = battle::ends_round(s.chr[n.0], n.1).then_some(n.0);
                    screen.turn_over((side, line), s.chr[1], loser);
                }
            }
            // side 0's turn: it may choose from `HAND` on, until its choice, `CHOICE` or `SPECIAL` updates before its line
            if let Some(n) = next.filter(|n| early.is_none() && n.0 == 0 && gap > battle::TURN + battle::CHOICE)
                && !battle::ends_round(s.chr[0], n.1)
            {
                let special = n.1 == battle::special_line(0, false);
                if i == lead + over + battle::HAND {
                    screen.choosing(true);
                } else if i + if special { battle::SPECIAL } else { battle::CHOICE } == whole {
                    screen.choosing(false);
                }
            }
            // a special's cost, icon and used-up mark, or a counter's mark, on the update before their line
            if let Some(n) = next.filter(|_| i + 1 == whole) {
                screen.coming(n.0, n.1);
                if gain.is_some() {
                    screen.gauges(n.2.gauge);
                }
                if battle::marks_used(n.1) {
                    screen.mark(n.0);
                }
            }
            screen.step();
            screen_tones.extend(screen.tones().into_iter().map(|id| (base + i, id)));
            if starts && hud::flat(i as f32) {
                return vec![clear.clone()];
            }
            // a card's text is its line's (the hand's decide shows it)
            let (card, cards) = match &coming {
                Some((b, text, after)) if i + hud::lead_in(b) >= whole => {
                    (Some((*b, i as f32 - whole as f32)), [text.as_str(), after])
                }
                _ => (banner.map(|b| (b, i as f32)), [subtitle.as_str(), &next_card]),
            };
            let v = hud::View {
                meters: screen.meters,
                under: screen.under,
                chr: s.chr[0],
                hand: None,
                subtitle: !subtitle.is_empty() && i < text_ends,
                round: starts.then_some((round - 1, i as f32)),
                ended: ends_round.then_some((round - 1, side ^ 1, i as f32)),
                banner: card,
                prompt: match &buttons {
                    Some(p) if i + 1 == whole => Some((p.clone(), -1.0)),
                    _ => input.clone().map(|p| (hud::Prompt::landed(p), i as f32)),
                },
                // on the update before the next scene its prompt is the current one, so this scene's is carried
                carried: match &buttons {
                    Some(_) if i + 1 == whole => input.clone().map(|p| (hud::Prompt::landed(p), i as f32)),
                    _ => carried.clone().map(|(p, f)| (p, f + i as f32)),
                },
                fx: screen.fx(),
                t,
            };
            let shown = if i < text_ends { hud::subtitle_page(&subtitle, i as f32, page) } else { "" };
            hud.draws(data, r, &v, shown, cards)
        };
        let h = write_frames(a, data, &mut r, &mut sc, frames, lead, name, &mut overlay);
        carried = input.clone().map(|p| (hud::Prompt::landed(p), frames as f32));
        heard.extend(h.into_iter().map(|(i, s)| (base + i, s)));
        let se = |id| scene::Sound::Se { chr: None, id };
        heard.extend(screen_tones.into_iter().map(|(i, id)| (i, se(id))));
        // side 0's prompt tones (es_s_btl), on their frames of the scene
        let tones = input.map_or(vec![], |p| hud::Prompt::landed(p).sounds());
        heard.extend(
            tones
                .into_iter()
                .filter(|&(t, _)| t < frames as f32)
                .map(|(t, id)| (base + t as u32, scene::Sound::Se { chr: None, id })),
        );
        n += frames;
    }
    write_audio(a, data, heard, &fades, n);
    println!("{n} frames -> {}", a.out);
}

/// A battle's scene: its stage, with `speaker`'s character as the scene's side 0.
fn battle_scene(
    a: &mut Args,
    data: &Data,
    s: &battle::Setup,
    speaker: usize,
    r: &mut render::Renderer,
) -> Scene {
    (a.stage, a.role, a.scene, a.lip) = (s.stage, speaker, None, None);
    a.chars = vec![
        BATTLE[s.chr[speaker]].into(),
        BATTLE[s.chr[speaker ^ 1]].into(),
    ];
    Scene::build(a, data, r)
}

/// The gauges `battle::SETTLE` updates after a scene: side `side`'s `line` comes next with the gauges `then`, but a
/// special's cost shows only with its line.
fn gain(now: [i32; 2], mut then: [i32; 2], side: usize, line: usize) -> [i32; 2] {
    if line == battle::special_line(side, side == 1) {
        then[side] = now[side];
    }
    then
}

/// Starts battle side `side`'s talk line `line` on the scene, swapping the characters when the speaker changes.
/// Returns the update the scene is finished on (`scene::finished`).
fn start_line(
    sc: &mut Scene,
    data: &Data,
    s: &battle::Setup,
    rng: &mut battle::Rng,
    speaker: &mut usize,
    side: usize,
    line: usize,
) -> u32 {
    let me = BATTLE[s.chr[side]];
    let other = BATTLE[s.chr[side ^ 1]];
    let (scene, lip, rows, voice, movie, listener) = data.talk_line(&format!("{me}:{line}"), s.stage, Some(other));
    let cmds = data.scene(&scene);
    let frames = |v: Option<u32>| audio::adx_frames(&data.file(v?));
    let reply = cmds.iter().find(|c| c.op == 0x44);
    let reply = reply.and_then(|c| *sc.player.replies.get(c.a[0] as usize)?.get(s.chr[side ^ 1])?);
    let over = scene::finished(
        &cmds,
        frames(voice),
        frames(reply),
        movie.and_then(|m| movie::length(&data.rom.file(&data.iso, m).unwrap_or_default())),
    );
    let listener = listener.map_or(vec![], |l| data.scene(&l));
    if side != *speaker {
        sc.swap();
        *speaker = side;
    }
    sc.player.next_scene(cmds, listener, [side, side ^ 1], sc.now + 1);
    sc.player.lip = lip.as_ref().map(|l| data.lip(me, l));
    sc.player.rand = [rng.next(), rng.next()];
    sc.player.random_rows = rows;
    sc.player.voice = voice;
    // a new scene opens its movie afresh, even one started on the same frame
    (sc.player.movie, sc.movie) = (movie, None);
    sc.now = -1;
    sc.player.step(-1, &|id| data.file(id));
    over.max(1) as u32
}

mod window {
    use super::*;
    use battle::{Card, Choice};
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
    use std::sync::{LazyLock, mpsc};
    use std::time::{Duration, Instant};
    use winit::application::ApplicationHandler;
    use winit::event::WindowEvent;
    use winit::event_loop::{ActiveEventLoop, EventLoop};
    use winit::keyboard::{KeyCode, PhysicalKey};
    use winit::window::{Window, WindowId};

    /// The update `write` is on; u32::MAX in the window, which runs on real time.
    static UPDATE: AtomicU32 = AtomicU32::new(u32::MAX);
    /// --start: the first update `write` draws a picture of.
    static FROM: AtomicU32 = AtomicU32::new(0);

    /// The window's clock. `write` moves it one update a frame: a little over 1/30 s, so none is rounded down.
    fn now() -> Instant {
        static START: LazyLock<Instant> = LazyLock::new(Instant::now);
        match UPDATE.load(Relaxed) {
            u32::MAX => Instant::now(),
            n => *START + Duration::from_nanos(33_334_000) * n,
        }
    }

    /// The game's updates since `t`, 30 a second: its frame rate, the float at `DAT_001682f0` + 4, is 30.0
    /// (`FUN_00002f1c`).
    fn updates(t: Instant) -> u32 {
        (since(t) * 30.0) as u32
    }

    /// The seconds since `t` on that clock.
    fn since(t: Instant) -> f32 {
        now().duration_since(t).as_secs_f32()
    }

    /// Side 0's turn: its hand, the slots that can start a combo, and whether the gauge is full.
    type Ask = ([Option<Card>; 3], Vec<usize>, bool);

    /// What the battle thread sends: a (side, talk line) scene to show, or side 0's turn.
    enum Ev {
        Show(
            usize,
            usize,
            hud::Meters,
            Option<hud::Banner>,
            Option<battle::Input>,
            Option<(u32, bool)>,
        ),
        /// side 0's turn starts: the bar and gauges as they stand (the last card's gauge has risen)
        Meters(hud::Meters),
        Ask(Ask),
        /// the match is over: rounds won by each side and side 0's award bits
        End([usize; 2], u32),
    }

    /// Side 0 played from the window: the battle thread waits here for the player's choices and presses.
    struct Remote {
        ev: mpsc::Sender<Ev>,
        pick: mpsc::Receiver<Choice>,
        landed: mpsc::Receiver<bool>,
    }

    impl battle::Me for Remote {
        fn turn(&mut self, b: &battle::Battle) {
            let _ = self.ev.send(Ev::Meters(hud::Meters {
                bar: b.bar,
                gauge: b.gauge,
            }));
        }
        fn choose(&mut self, hand: &[Option<Card>; 3], combos: &[usize], full: bool) -> Choice {
            let _ = self.ev.send(Ev::Ask((hand.clone(), combos.to_vec(), full)));
            self.pick.recv().unwrap_or_else(|_| left())
        }
        fn landed(&mut self, _: &battle::Input) -> bool {
            self.landed.recv().unwrap_or_else(|_| left())
        }
    }

    /// The match was left (Esc, or the window closed): its battle thread ends without a panic message.
    fn left() -> ! {
        std::panic::resume_unwind(Box::new(()))
    }

    /// An empty hand slot's text (live, test 102).
    const NO_CARD: &str = "……";

    /// A battle in the window: the scenes the battle thread sends play one after another; then side 0's turn waits
    /// for the keys. ←/→ move the cursor, Z plays the card (○), X starts a combo with it (□), C a special (△). The
    /// button prompts take Z ○, X □, C △, V ✕, A L, S R, A and S held together L + R.
    /// shortcut: the hand's lines are printed to the terminal; the battle screen draws the front card's text and,
    /// during a turn, the old front card's, but not the spread view (L)
    pub struct Live {
        setup: battle::Setup,
        ev: mpsc::Receiver<Ev>,
        pick: mpsc::Sender<Choice>,
        /// the scenes' random numbers, as --out draws them
        rng: battle::Rng,
        speaker: usize,
        /// when the current line started
        start: Instant,
        /// the frame the line is finished on, and whether the next one starts right then (an interrupt's cut, a
        /// press decided by a key) or after `battle::gap`
        done: i32,
        cut: bool,
        /// the playing line, the next event while it waits for its frame, and when side 0 last chose
        line: (usize, usize),
        next: Option<Ev>,
        chosen: Option<Instant>,
        /// side 0's hand as △ or an empty slot left it, which goes over `hud::SHORT` updates
        short: Option<(hud::Hand, String)>,
        /// whether the line's subtitle has gone (`battle::TURN`)
        text_over: bool,
        /// from `hud::lead_in` on: the next line's card, its text and its next one's, and the frame it starts on
        coming: Option<(Option<hud::Banner>, [String; 2], i32)>,
        /// that line's button sequence, which shows from the update before it (`hud::Prompt::before`)
        buttons: Option<hud::Prompt>,
        ask: Option<Ask>,
        cursor: usize,
        /// when side 0's turn started, which starts its time limit (FUN_0003c538, FUN_0007484c), or None once the
        /// time-out was taken; and the hand's last turn: the old front card, whether it turned to the right, and when
        asked: Option<Instant>,
        turn: Option<(usize, bool, Instant)>,
        /// the hand's tones not yet played (FUN_00078278: the cursor 0; FUN_0003f5e8: the card's choice), and the
        /// choice's own tone 3 to start (true) or stop (false) (FUN_0007484c, stopped when the choice ends)
        hand_tones: Vec<i32>,
        choosing: Option<bool>,
        /// the battle screen: its files, the bar and gauges of the scene playing, when it appeared
        hud: Hud,
        screen: hud::Shown,
        shown: Instant,
        /// frames `screen` has stepped since the line started
        stepped: u32,
        /// the playing line's text and its page time
        subtitle: (String, i16),
        /// the text of the combo's next card, which waits at the hand's place
        next_card: String,
        /// rounds started, whether the playing line starts one, and its card's banner
        rounds: usize,
        starts: bool,
        banner: Option<hud::Banner>,
        /// the winner of the round while its loser's line plays, and whether the BGM is out since then
        ended: Option<usize>,
        quiet: bool,
        /// the stage's clear colour, which shows alone around a round's title
        clear: Option<SpriteDraw>,
        /// side 0's button prompt in the playing scene, whether its result went to the battle thread, how many of
        /// its tones have played, and A and S held (L and R)
        prompt: Option<hud::Prompt>,
        /// the last scene's prompt and the frame its scene ended on (hud::View::carried)
        carried: Option<(hud::Prompt, f32)>,
        landed: mpsc::Sender<bool>,
        sent: bool,
        played: usize,
        held: [bool; 2],
        /// the match's result once it is over, and when it came; whether its jingle has started
        over: Option<([usize; 2], Instant)>,
        jingle: bool,
        /// the updates side 0 took to choose, and the match's award bits, for the result page
        thought: u32,
        awards: u32,
    }

    impl Live {
        /// The scene frame to draw now: the current line's, which goes on until the next event arrives.
        fn frame(&mut self, sc: &mut Scene, data: &Data) -> i32 {
            // side 0's time limit: once it has run out, the front card plays as ○ does (hud::TIME_LIMIT). The game
            // checks it only in the hand's states 0xC and 0xD (FUN_0003f0b8), so not during a turn.
            // Taken once; an empty front slot plays no card (battle::NO_CARD_LINE), as in the game (test 96).
            let up = self.asked.is_some_and(|a| since(a) * 30.0 >= hud::TIME_LIMIT);
            if self.ask.is_some() && up && !self.turning() {
                println!("time up: the front card plays (○)");
                self.asked = None;
                self.choose(Choice::Card(self.cursor));
            }
            // a round's start line plays after its title
            // shortcut: the scene's frame-0 sounds play as the title starts (--out holds them back); CMN scene 135,
            // the start line's in every setup tried, has none there
            let lead = if self.starts { hud::LEAD as i32 } else { 0 };
            let mut f = (since(self.start) * 30.0) as i32 - lead;
            // the BGM starts again, as --out mixes it
            self.quiet &= !(self.starts && f >= 3);
            // the prompt's result goes to the battle thread as soon as it is decided, at the latest at the line's end
            if let Some(p) = &mut self.prompt {
                // a race runs to its own end
                let race_end = p.input.race_end().map(|e| e as i32);
                if f >= race_end.unwrap_or(self.done) {
                    // a race stops on its own frame, as --out has it, whenever this frame was drawn
                    p.over(race_end.unwrap_or(f) as f32);
                }
                if let (false, Some(r)) = (self.sent, p.result()) {
                    println!("{}", if r { "landed" } else { "missed" });
                    let _ = self.landed.send(r);
                    self.sent = true;
                }
            }
            // a timed press decided by a key ends its scene 2 frames later (test 73), as --out cuts it
            if let Some(e) = self.prompt.as_ref().and_then(|p| p.ends()) {
                (self.done, self.cut) = (e as i32, true);
            }
            // a race's scene lasts until its result has shown, a round's loser's until the round card is over
            let race_over = self.prompt.as_ref().and_then(|p| p.race_over());
            let at_once = self.cut || race_over.is_some();
            let done = race_over.map_or(self.done, |e| e as i32);
            if f + 1 >= done && self.ask.is_none() && self.next.is_none() {
                // nothing yet: the battle thread is still playing the CPU's turn, or the match is over
                // `write`'s clock stands still, so it waits for the thread, but not while the thread itself waits
                // for a prompt's result
                let open = self.prompt.is_some() && !self.sent;
                self.next = match UPDATE.load(Relaxed) {
                    _ if open => None,
                    u32::MAX => self.ev.try_recv().ok(),
                    _ => self.ev.recv_timeout(Duration::from_secs(5)).ok(),
                };
            }
            // when the next event is due: a scene after the game's wait, a card of side 0's not before its choice's
            let mut turn = self.ask.is_some();
            let due = match &self.next {
                _ if self.ended.is_some() => (done + battle::SETTLE as i32).max(hud::ROUND_END as i32),
                Some(Ev::Show(side, line, m, banner, ..)) if !at_once => {
                    let combo = banner.map_or(0, |b| b.combo);
                    let gap = battle::gap(self.setup.chr, self.line, (*side, *line), combo);
                    turn = gap > battle::CHOICE;
                    if gap > battle::TURN && f >= done + battle::SETTLE as i32 {
                        self.screen.gauges(gain(self.screen.gauge(), m.gauge, *side, *line));
                    }
                    if f >= done + battle::SETTLE as i32 {
                        self.screen.line_over(self.line);
                    }
                    if f >= done + battle::TURN as i32 {
                        let loser = battle::ends_round(self.setup.chr[*side], *line).then_some(*side);
                        self.screen.turn_over(self.line, self.setup.chr[1], loser);
                    }
                    let ago = self.chosen.map(|c| (since(c) * 30.0) as i32);
                    let wait = if (36..=38).contains(line) { battle::SPECIAL } else { battle::CHOICE };
                    // shortcut: a key within 2 updates of the hand's opening blanks the hand until its decide starts
                    (done + gap as i32).max(ago.map_or(0, |a| f - a + wait as i32))
                }
                Some(Ev::Meters(_)) if !at_once => done + battle::SETTLE as i32,
                Some(Ev::Ask(_)) if !at_once => {
                    turn = true;
                    done + battle::HAND as i32
                }
                _ => done,
            };
            let last = matches!(self.next, Some(Ev::Show(..))) && f + 1 >= due;
            self.text_over |= last || turn && f >= done + battle::TURN as i32;
            let goes_on = matches!(&self.next, Some(Ev::Show(_, _, _, Some(b), ..)) if b.combo > 1);
            if let Some(b) = self.banner.filter(|_| !at_once && self.next.is_some() && !goes_on)
                && f >= done + battle::SETTLE as i32
            {
                self.screen.end_combo(&b);
            }
            if let Some(Ev::Show(side, line, m, banner, input, _)) = &self.next
                && self.coming.is_none()
                && f + banner.map_or(1, |b| hud::lead_in(&b) as i32) >= due
            {
                // what the next line starts early, as --out has it
                let text = data.line_text(self.setup.chr[*side], *line).0;
                let next_card = data.next_card_text(&self.setup, banner.as_ref());
                self.coming = Some((*banner, [text, next_card], due + lead));
                self.buttons = hud::Prompt::before(input);
                self.text_over = true;
                if !at_once && self.ended.is_none() && due - done > battle::TURN as i32 {
                    self.screen.gauges(m.gauge);
                }
                if battle::marks_used(*line) {
                    self.screen.mark(*side);
                }
                self.screen.coming(*side, *line);
            }
            if f >= due {
                match self.next.take() {
                    Some(Ev::Show(side, line, meters, banner, input, cut)) => {
                        (self.sent, self.played) = (false, 0);
                        (self.line, self.text_over, self.coming) = ((side, line), false, None);
                        // a special's start line, or a turn's with no card, comes before its hand has left
                        let soon = [battle::special_line(0, false), battle::NO_CARD_LINE].contains(&line);
                        self.chosen = self.chosen.filter(|_| self.short.is_some() && soon);
                        let starts = line == ROUND_START_LINE;
                        self.screen.set(meters, starts, banner.as_ref());
                        self.screen.cut_at(cut.filter(|c| c.1).map(|c| c.0));
                        if line == battle::NO_CARD_LINE {
                            self.screen.no_card(side);
                        }
                        self.rounds += starts as usize;
                        if starts {
                            self.cursor = 0;
                        }
                        (self.starts, self.banner) = (starts, banner);
                        self.ended = battle::ends_round(self.setup.chr[side], line).then_some(side ^ 1);
                        self.quiet |= self.ended.is_some();
                        self.subtitle = data.line_text(self.setup.chr[side], line);
                        self.next_card = data.next_card_text(&self.setup, banner.as_ref());
                        // the last line's frames that were not drawn, as --out steps them
                        sc.advance_to(data, due - 1);
                        self.clear = Some(sc.clear());
                        let (s, rng, speaker) = (&self.setup, &mut self.rng, &mut self.speaker);
                        let over = start_line(sc, data, s, rng, speaker, side, line);
                        (self.done, self.cut) = (cut.map_or(over, |c| c.0) as i32, cut.is_some());
                        self.carried = self.prompt.take().map(|p| (p, f as f32));
                        self.prompt = input.map(|i| hud::Prompt::new(i.starting_at(over + battle::SETTLE)));
                        (self.start, f, self.stepped) = (now(), 0, 0);
                        const KEYS: [&str; 7] = [
                            "△ (C)",
                            "○ (Z)",
                            "✕ (V)",
                            "□ (X)",
                            "L (A)",
                            "R (S)",
                            "L+R (A+S)",
                        ];
                        match self.prompt.as_ref().map(|p| &p.input) {
                            Some(battle::Input::Press(p)) => println!(
                                "press {} on frame {}{}",
                                KEYS[p.key() as usize],
                                p.frame,
                                if p.wide() { " (mash)" } else { "" }
                            ),
                            Some(battle::Input::Sequence(b)) => {
                                let keys: Vec<_> = b.iter().map(|&k| KEYS[k as usize]).collect();
                                println!("buttons {}", keys.join(" "))
                            }
                            Some(i @ battle::Input::Race { prompts, .. }) => {
                                let keys: Vec<_> = prompts.iter().map(|&k| KEYS[k as usize]).collect();
                                let at = i.race_intro().unwrap_or(0);
                                println!("race: press {} from frame {at}", keys.join(" "))
                            }
                            None => {}
                        }
                    }
                    // a card with no reply: its gauge rises as its scene ends (no tone when nothing changed)
                    Some(Ev::Meters(m)) => self.screen.set(m, false, None),
                    Some(Ev::Ask(ask)) => {
                        (self.asked, self.turn) = (Some(now()), None);
                        self.choosing = Some(true);
                        self.screen.choosing(true);
                        self.ask = Some(ask);
                        self.prompt();
                    }
                    Some(Ev::End(won, awards)) => {
                        self.awards = awards;
                        println!(
                            "match over {}-{}: Z goes on (the start screen, or a story's result pages)",
                            won[0], won[1]
                        );
                        self.over = Some((won, now()));
                    }
                    None => {}
                }
            }
            sc.first + f.max(0)
        }

        /// Side 0's hand while it chooses.
        fn hand(&self) -> Option<hud::Hand> {
            let (hand, combos, _) = self.ask.as_ref()?;
            Some(hud::Hand {
                kinds: hand.clone().map(|c| c.map(|c| c.kind)),
                front: self.cursor,
                turn: self
                    .turn
                    .map(|(old, right, at)| (old, right, since(at) * 30.0)),
                open: self.asked.map_or(hud::TIME_LIMIT, |a| since(a) * 30.0),
                marks: [0, 1, 2].map(|i| {
                    let cut_in = hand[i].as_ref().is_some_and(|c| c.cut_in);
                    hud::mark(combos.contains(&i), cut_in)
                }),
                short: None,
            })
        }

        /// The battle screen's sprites now: the meters, and the hand while side 0 chooses.
        fn hud(&mut self, data: &Data, r: &mut render::Renderer) -> Vec<SpriteDraw> {
            let gone = self.chosen.map(|c| since(c) * 30.0).filter(|&u| u < hud::SHORT);
            let left = self.short.as_ref().zip(gone);
            let hand = self.hand().or(left.map(|((h, _), u)| hud::Hand { short: Some(u), turn: None, ..*h }));
            // while side 0 chooses, the front card's text (NO_CARD for an empty slot) and, during a turn, the old front
            // card's; after the choice, the played card's, which is its line's (the hand's decide shows it), and a
            // combo's next card's
            let text = |i: usize| {
                let card = self.ask.as_ref().and_then(|a| a.0[i].as_ref());
                card.map_or(NO_CARD, |c| c.text.as_str())
            };
            let cards = match &self.ask {
                Some(_) => [text(self.cursor), self.turn.map_or("", |t| text(t.0))],
                None if left.is_some() => [left.map_or("", |((_, text), _)| text.as_str()), ""],
                None => [self.subtitle.0.as_str(), self.next_card.as_str()],
            };
            let line_t = since(self.start) * 30.0;
            let (banner, cards) = match &self.coming {
                Some((Some(b), [text, after], due)) => (Some((*b, line_t - *due as f32)), [text.as_str(), after]),
                _ => (self.banner.map(|b| (b, line_t)), cards),
            };
            // one step per line frame from its start, as --out does, so a line's load time is not stepped
            let now = line_t as u32 + 1;
            for _ in self.stepped..now {
                self.screen.step();
            }
            self.stepped = self.stepped.max(now);
            if let (true, Some(c)) = (self.starts && hud::flat(line_t), &self.clear) {
                return vec![c.clone()];
            }
            // on the update before the next line its prompt is the current one, so this line's is carried
            let current = self.prompt.clone().map(|p| (p, line_t));
            let (prompt, carried) = match (&self.buttons, &self.coming) {
                (Some(p), Some(c)) if line_t >= c.2 as f32 - 1.0 => (Some((p.clone(), line_t - c.2 as f32)), current),
                _ => (current, self.carried.clone().map(|(p, f)| (p, f + line_t))),
            };
            let v = hud::View {
                meters: self.screen.meters,
                under: self.screen.under,
                chr: self.setup.chr[0],
                hand,
                subtitle: !self.subtitle.0.is_empty() && !self.text_over,
                round: self
                    .starts
                    .then_some((self.rounds.saturating_sub(1), line_t)),
                ended: self.ended.map(|w| (self.rounds.saturating_sub(1), w, line_t)),
                banner,
                prompt,
                carried,
                fx: self.screen.fx(),
                t: since(self.shown) * 30.0,
            };
            let shown = match self.text_over {
                true => "",
                false => hud::subtitle_page(&self.subtitle.0, line_t, self.subtitle.1),
            };
            let Some((won, _)) = self.over else {
                return self.hud.draws(data, r, &v, shown, cards);
            };
            // port-only: the match's result over the last scene, once the round card has gone; the battle screen
            // stays hidden. shortcut: the game plays the winner's line here; `After` has the result pages
            let mut out = vec![];
            let result = if won[0] > won[1] { "勝利" } else { "敗北" };
            self.hud
                .text(data, r, result, false, true, 48.0, [240.0, 130.0], &mut out);
            let score = format!("{} - {}", won[0], won[1]);
            self.hud
                .text(data, r, &score, false, true, 24.0, [240.0, 166.0], &mut out);
            self.hud
                .text(data, r, "Z", false, true, 14.0, [240.0, 262.0], &mut out);
            out
        }

        /// The finished match's numbers for the story battle `at`.
        fn score(&self, at: (usize, usize)) -> Option<result::Score> {
            let won = self.over?.0;
            let won = won[0] > won[1];
            let (time, awards) = (self.thought, self.awards);
            let rank = result::rank(won, self.setup.tutorial, time, awards);
            Some(result::Score { at, won, time, awards, rank })
        }

        /// The battle screen's tones since the last call and the prompt's tones due by now that have not played yet.
        fn tones(&mut self) -> Vec<i32> {
            let t = since(self.start) * 30.0;
            let due: Vec<i32> = self.prompt.as_ref().map_or(vec![], |p| {
                let s = p.sounds().into_iter().skip(self.played);
                s.take_while(|s| s.0 <= t).map(|s| s.1).collect()
            });
            self.played += due.len();
            let mut tones = self.screen.tones();
            tones.append(&mut self.hand_tones);
            tones.extend(due);
            tones
        }

        fn key(&mut self, k: KeyCode, down: bool) {
            match k {
                KeyCode::KeyA => self.held[0] = down,
                KeyCode::KeyS => self.held[1] = down,
                _ => {}
            }
            if !down {
                return;
            }
            let Some((hand, _, _)) = &self.ask else {
                // a button for the prompt: △ ○ ✕ □ L R L+R as 0-6
                let key = match k {
                    KeyCode::KeyC => 0,
                    KeyCode::KeyZ => 1,
                    KeyCode::KeyV => 2,
                    KeyCode::KeyX => 3,
                    KeyCode::KeyA | KeyCode::KeyS if self.held == [true; 2] => 6,
                    KeyCode::KeyA => 4,
                    KeyCode::KeyS => 5,
                    _ => return,
                };
                let t = since(self.start) * 30.0;
                if let Some(p) = &mut self.prompt {
                    p.key(key, t);
                }
                return;
            };
            // a turn takes 4 updates (states 1 and 2): the game drops ← and → then (FUN_00074c54, FUN_00074d9c) and
            // reads ○ and □ only in states 0xC and 0xD (FUN_0003f0b8, FUN_000748e0); △ has no such check
            // (FUN_0003dac4)
            if self.turning() && k != KeyCode::KeyC {
                return;
            }
            let c = match k {
                KeyCode::ArrowLeft | KeyCode::ArrowRight => {
                    let step = if k == KeyCode::ArrowLeft { 2 } else { 1 };
                    // one place, onto an empty slot too (FUN_00078278); the front slot stays as it is from turn to turn
                    // (live, test 102)
                    let old = self.cursor;
                    self.cursor = (old + step) % 3;
                    self.turn = Some((old, k == KeyCode::ArrowRight, now()));
                    self.hand_tones.push(0);
                    return self.prompt();
                }
                KeyCode::KeyZ => Choice::Card(self.cursor),
                // □ on an empty slot plays no card, as ○ does (FUN_0003f5e8 takes the empty slot's path first)
                KeyCode::KeyX if hand[self.cursor].is_none() => Choice::Card(self.cursor),
                KeyCode::KeyX => Choice::Combo(self.cursor),
                KeyCode::KeyC => Choice::Special,
                _ => return,
            };
            self.choose(c);
        }

        /// Whether side 0's hand is turning (the 4 updates after ← or →).
        fn turning(&self) -> bool {
            self.turn.is_some_and(|t| since(t.2) * 30.0 < 4.0)
        }

        /// Plays side 0's choice, if its hand allows it.
        fn choose(&mut self, c: Choice) {
            let Some((hand, combos, full)) = &self.ask else {
                return;
            };
            if !battle::allowed(c, hand, combos, *full) {
                return println!("{c:?} can't be played now");
            }
            // FUN_0003f5e8: a card plays its tone, □ starting a combo 23; △ none, as in the game (test 55)
            match c {
                // an empty slot plays tone 0 (FUN_0003f5e8 with no deck position)
                Choice::Card(i) => self.hand_tones.push(hand[i].as_ref().map_or(0, |c| c.tone())),
                Choice::Combo(_) => self.hand_tones.push(23),
                Choice::Special => {}
            }
            // the hand leaves by its short exit after △ and an empty slot (its +0x40 is 3; live, test 102)
            let card = hand[self.cursor].as_ref();
            let short = c == Choice::Special || card.is_none();
            let text = card.map_or(NO_CARD, |c| &c.text).to_string();
            self.short = self.hand().filter(|_| short).map(|h| (h, text));
            let _ = self.pick.send(c);
            // battle +0x80 counts the updates in state 1 (`FUN_00035c94`); the time-out has taken `asked`
            // shortcut: a turn of the hand can stretch it past the limit by up to 4 updates, which are not counted
            self.thought += self.asked.map_or(hud::TIME_LIMIT, |a| (since(a) * 30.0).min(hud::TIME_LIMIT)) as u32;
            (self.ask, self.choosing, self.chosen) = (None, Some(false), Some(now()));
            self.screen.choosing(false);
        }

        fn prompt(&self) {
            let Some((hand, combos, full)) = &self.ask else {
                return;
            };
            let special = if *full { ", C special (△)" } else { "" };
            let at = match UPDATE.load(Relaxed) {
                u32::MAX => String::new(),
                n => format!(" (update {n})"),
            };
            println!("your turn{at}: ←/→ card, Z play (○), X combo (□){special}");
            for (i, c) in hand.iter().enumerate() {
                let Some(c) = c else { continue };
                println!(
                    "{} {} line {:<3} type {} x{:.1}{}  {}",
                    if i == self.cursor { ">" } else { " " },
                    i + 1,
                    c.line,
                    c.kind,
                    c.factor,
                    if combos.contains(&i) { " combo" } else { "" },
                    c.text.replace('\n', " ")
                );
            }
        }
    }

    /// The battles of the start screen, as `--battle` takes them, with their label: the story's (chapter 0's one,
    /// four in each of chapters 1-5; empty setups, mode 0, left out) and the 4 other battles.
    fn battles(data: &Data) -> Vec<(String, String)> {
        // port-only: the labels are the engine's, in the game's font
        const NAMES: [&str; 12] = [
            "阿良々木暦",
            "戦場ヶ原ひたぎ",
            "八九寺真宵",
            "千石撫子",
            "羽川翼",
            "神原駿河",
            "ブラック羽川",
            "忍野メメ",
            "忍野忍",
            "",
            "阿良々木火憐",
            "阿良々木月火",
        ];
        let story = (0..6).flat_map(|c| {
            (0..4).map(move |b| (format!("{c}:{b}"), format!("第{c}章 第{}戦", b + 1)))
        });
        let other = (0..4).map(|n| (format!("other:{n}"), format!("番外 {}", n + 1)));
        story
            .chain(other)
            .filter_map(|(arg, title)| {
                let s = battle::setup(&data.registry.0, &arg);
                // checked first: an empty setup's characters need not be valid
                (s.mode != 0).then(|| {
                    let label = format!("{title}　{} 対 {}", NAMES[s.chr[0]], NAMES[s.chr[1]]);
                    (arg, label)
                })
            })
            .collect()
    }

    /// The start screen: the battles over the chosen one's stage, the chosen one in 【】. ↑/↓ choose, Z (or Enter)
    /// starts it, Esc ends the program.
    struct Menu {
        battles: Vec<(String, String)>,
        cursor: usize,
        hud: Hud,
    }

    impl Menu {
        fn new(data: &Data) -> Menu {
            Menu {
                battles: battles(data),
                cursor: 0,
                hud: Hud::default(),
            }
        }

        fn draws(&mut self, data: &Data, r: &mut render::Renderer) -> Vec<SpriteDraw> {
            const ROWS: usize = 7;
            let mut out = vec![];
            let top = self
                .cursor
                .saturating_sub(ROWS / 2)
                .min(self.battles.len().saturating_sub(ROWS));
            for (i, (_, label)) in self.battles.iter().enumerate().skip(top).take(ROWS) {
                let text = if i == self.cursor {
                    format!("【{label}】")
                } else {
                    label.clone()
                };
                let y = 60.0 + 28.0 * (i - top) as f32;
                self.hud
                    .text(data, r, &text, false, true, 20.0, [240.0, y], &mut out);
            }
            // the game's font has no arrows
            let help = "上下 選択　Z 決定　Esc 終了";
            self.hud
                .text(data, r, help, false, true, 14.0, [240.0, 262.0], &mut out);
            out
        }
    }

    /// A page's updates since it started: once the screen has faded in (the manager's vt+0x34 as the fade in ends,
    /// `FUN_0001f0fc`, `FUN_00018d6c`), and on a drawn frame, after its files have loaded, so none is skipped.
    fn page_updates(start: &mut Option<Instant>, fading: bool) -> u32 {
        if fading && start.is_none() { 0 } else { updates(*start.get_or_insert_with(now)) }
    }

    /// The game's title page (`menu::Title`) in the window, stepped 30 times a second.
    struct TitleScreen {
        page: menu::Title,
        hud: Hud,
        /// as `page_updates` sets it
        start: Option<Instant>,
        steps: u32,
    }

    impl TitleScreen {
        fn new() -> TitleScreen {
            println!("title");
            TitleScreen {
                page: menu::Title::new(false),
                hud: Hud::default(),
                start: None,
                steps: 0,
            }
        }

        /// Steps the page to now; its shown animations, the cursor bar on its choice's node.
        fn draws(&mut self, data: &Data, r: &mut render::Renderer, fading: bool) -> Vec<SpriteDraw> {
            let id = menu::TITLE_FILE;
            self.hud.load(data, r, id);
            let (ama, sizes) = &self.hud.files[&id];
            let now = page_updates(&mut self.start, fading);
            for _ in self.steps..now {
                self.page.step(|i| ama.len(i));
            }
            self.steps = self.steps.max(now);
            let mut out = vec![];
            for (i, a) in self.page.anims.iter().enumerate() {
                if !a.shown() {
                    continue;
                }
                let at = match i {
                    3 => ama
                        .node_pos(4, self.page.anims[4].t, self.page.bar_node())
                        .unwrap_or_default(),
                    _ => [0.0; 2],
                };
                let set = HUD_SET + id as usize;
                sprite_draws(ama, sizes, set, i, a.t, HUD_LAYER, at, &mut out);
            }
            out
        }
    }

    /// The game's logo page (`menu::Logo`) in the window, stepped 30 times a second as the title.
    struct LogoScreen {
        page: menu::Logo,
        hud: Hud,
        start: Option<Instant>,
        steps: u32,
    }

    impl LogoScreen {
        fn new() -> LogoScreen {
            println!("logo");
            LogoScreen {
                page: menu::Logo::new(),
                hud: Hud::default(),
                start: None,
                steps: 0,
            }
        }

        /// Steps the page to now, `speaking` while the navigator's voice plays; the background, the logo and its fade.
        fn draws(&mut self, data: &Data, r: &mut render::Renderer, speaking: bool) -> Vec<SpriteDraw> {
            let id = menu::LOGO_FILE;
            self.hud.load(data, r, id);
            let now = page_updates(&mut self.start, false);
            for _ in self.steps..now {
                self.page.step(speaking);
            }
            self.steps = self.steps.max(now);
            let (ama, sizes) = &self.hud.files[&id];
            let mut out = vec![];
            for anim in [0, 2 + self.page.at] {
                sprite_draws(ama, sizes, HUD_SET + id as usize, anim, 0.0, HUD_LAYER, [0.0; 2], &mut out);
            }
            out.push(screen_fill([1.0, 1.0, 1.0, (255.0 * self.page.level()).trunc() / 255.0]));
            out
        }
    }

    /// The game's main menu page (`menu::MainMenu`) in the window, stepped 30 times a second as the title.
    struct MainScreen {
        page: menu::MainMenu,
        hud: Hud,
        /// system text group 1 (ID14266): the descriptions
        texts: Vec<String>,
        /// system text group 0 (ID14267): the button bar's labels
        labels: Vec<String>,
        /// the quit dialog and its texts, while it shows
        dialog: Option<(menu::Dialog, Vec<String>)>,
        /// as the title's
        start: Option<Instant>,
        steps: u32,
        /// ID14203's frame
        skyline: f32,
    }

    /// The description's size and centre (`FUN_0009f474`: size 14, on ID14203's segment 1 at (240, 220)), drawn as
    /// `text_block`.
    const DESC_SIZE: f32 = 14.0;
    const DESC_AT: [f32; 2] = [240.0, 220.0];

    /// One frame of a page's dialog, its tones and voices handed to the page's.
    fn step_dialog(
        dialog: &mut Option<(menu::Dialog, Vec<String>)>,
        ama: &sprite::Ama,
        tones: &mut Vec<i32>,
        voices: &mut Vec<usize>,
    ) {
        if let Some((d, _)) = dialog {
            d.step(|i| ama.len(i));
            tones.append(&mut d.tones);
            voices.append(&mut d.voices);
        }
    }

    /// A closed dialog's answer (true for はい); the dialog is gone after.
    fn take_answer(dialog: &mut Option<(menu::Dialog, Vec<String>)>) -> Option<bool> {
        let yes = dialog.as_ref()?.0.answer?;
        *dialog = None;
        println!("dialog: {}", if yes { "yes" } else { "no" });
        Some(yes)
    }

    impl MainScreen {
        fn new(data: &Data) -> MainScreen {
            println!("main menu");
            let n = sprite::Ama(data.file(menu::MAIN_FILES[3])).anims();
            MainScreen {
                page: menu::MainMenu::new(&data.registry.0, n),
                hud: Hud::default(),
                texts: strings(&data.file(14266)),
                labels: strings(&data.file(14267)),
                dialog: None,
                start: None,
                steps: 0,
                skyline: 0.0,
            }
        }

        /// ✕: at the items, the quit dialog (group 1 text 26, タイトルに戻ります…; はい's tone 1).
        fn cancel(&mut self, data: &Data) {
            if self.page.cancel() {
                let message = self.texts.get(26).cloned().unwrap_or_default();
                let texts = yes_no(message, &self.labels);
                self.dialog = Some((menu::Dialog::new(&data.registry.0, 1, menu::dialog_shows(&texts), true), texts));
                println!("dialog");
            }
        }

        /// Steps the page to now; the background, header, skyline, ID14199's shown animations (the cursor bars on
        /// their item and row) and the description.
        fn draws(&mut self, data: &Data, r: &mut render::Renderer, fading: bool) -> Vec<SpriteDraw> {
            for id in menu::MAIN_FILES {
                self.hud.load(data, r, id);
            }
            self.hud.load(data, r, menu::DIALOG_FILE);
            let now = page_updates(&mut self.start, fading);
            let items = &self.hud.files[&menu::MAIN_FILES[3]].0;
            let boxes = &self.hud.files[&menu::DIALOG_FILE].0;
            for _ in self.steps..now {
                // the page sees the answer the update after the dialog has closed, and stands still behind it
                // (`FUN_0009a08c`, `Dialog::stepped`; test 93)
                if take_answer(&mut self.dialog) == Some(true) {
                    self.page.quit();
                }
                if self.dialog.as_ref().is_none_or(|(d, _)| !d.stepped) && self.page.result.is_none() {
                    self.page.step(|i| items.len(i));
                    self.skyline += 1.0;
                }
                step_dialog(&mut self.dialog, boxes, &mut self.page.tones, &mut self.page.voices);
            }
            self.steps = self.steps.max(now);
            let mut out = vec![];
            // the background and header held on frame 0; the skyline plays on its own
            for (id, t) in [(14197, 0.0), (14201, 0.0), (14203, self.skyline)] {
                let (ama, sizes) = &self.hud.files[&id];
                sprite_draws(ama, sizes, HUD_SET + id as usize, 0, t, HUD_LAYER, [0.0; 2], &mut out);
            }
            let id = menu::MAIN_FILES[3];
            let (ama, sizes) = &self.hud.files[&id];
            for (i, a) in self.page.anims.iter().enumerate() {
                if !a.shown() {
                    continue;
                }
                let at = match self.page.bar(i) {
                    Some((anim, t, Some(node))) => ama.node_pos(anim, t, node).unwrap_or_default(),
                    Some((anim, t, None)) => ama.root_pos(anim, t),
                    None => [0.0; 2],
                };
                let set = HUD_SET + id as usize;
                sprite_draws(ama, sizes, set, i, a.t, HUD_LAYER, at, &mut out);
            }
            if let Some(text) = self.page.text().and_then(|i| self.texts.get(i)) {
                text_block(&mut self.hud, data, r, text, DESC_SIZE, DESC_AT, &mut out);
            }
            if let Some((d, texts)) = &self.dialog {
                dialog_draws(&mut self.hud, data, r, d, texts, &mut out);
            }
            // the page's start opens the bar (`FUN_00096354`): none during the fade in (test 93)
            if self.start.is_some() {
                bar_draws(&mut self.hud, data, r, &self.labels, &menu::MAIN_BAR, &mut out);
            }
            out
        }
    }

    /// A line's width on screen at `size`: its advances, scaled by size / 24 (`pgf::Font::scale_box`).
    fn text_width(hud: &mut Hud, data: &Data, text: &str, size: f32) -> f32 {
        let font = hud.font.get_or_insert_with(|| pgf::Font::parse(data.font.clone()));
        font.advance(text) * size / font.scale_box(false)
    }

    /// A text drawn as the menus' centred texts (anchors 2 / 2, `FUN_00021628`): its rows left-aligned in a block
    /// centred on `centre`, the block n × (`size` + 2) high and as wide as its widest row; row k's top is
    /// k × (`size` + 2 + 8s) below the block's (s = size / 24), with the 2 above its line box (measured, test 102).
    fn text_block(
        hud: &mut Hud,
        data: &Data,
        r: &mut render::Renderer,
        text: &str,
        size: f32,
        centre: [f32; 2],
        out: &mut Vec<SpriteDraw>,
    ) {
        let rows: Vec<&str> = text.lines().collect();
        let widths: Vec<f32> = rows.iter().map(|row| text_width(hud, data, row, size)).collect();
        let left = centre[0] - widths.iter().fold(0.0f32, |a, &w| a.max(w)) / 2.0;
        let pitch = size + 2.0 + 8.0 * size / 24.0;
        let top = centre[1] - rows.len().max(1) as f32 * (size + 2.0) / 2.0;
        for (k, row) in rows.iter().enumerate() {
            let at = [left + widths[k] / 2.0, top + 2.0 + size + pitch * k as f32];
            hud.text(data, r, row, false, false, size, at, out);
        }
    }

    /// A yes/no dialog's texts: the message, はい and いいえ (system text group 0, texts 12 and 13).
    fn yes_no(message: String, labels: &[String]) -> Vec<String> {
        let label = |i: usize, s: &str| labels.get(i).cloned().unwrap_or_else(|| s.to_string());
        vec![message, label(12, "はい"), label(13, "いいえ")]
    }

    /// A dialog (`menu::Dialog`) over a page: the page whitened (0xC0FFFFFF over the whole screen,
    /// `FUN_0008a6dc`), the box's anims (the cursor bar moved down to its row) and its texts on their anchors.
    fn dialog_draws(
        hud: &mut Hud,
        data: &Data,
        r: &mut render::Renderer,
        d: &menu::Dialog,
        texts: &[String],
        out: &mut Vec<SpriteDraw>,
    ) {
        if !d.shown() {
            return;
        }
        out.push(screen_fill([1.0, 1.0, 1.0, 192.0 / 255.0]));
        let id = menu::DIALOG_FILE;
        hud.load(data, r, id);
        let (ama, sizes) = &hud.files[&id];
        let set = HUD_SET + id as usize;
        for (i, a) in d.anims.iter().enumerate() {
            if !a.shown() {
                continue;
            }
            let at = if i == 5 {
                let (anim, seg) = d.bar();
                [0.0, ama.node_pos(anim, d.anims[anim].t, seg).map_or(0.0, |p| p[1])]
            } else {
                [0.0; 2]
            };
            sprite_draws(ama, sizes, set, i, a.t, HUD_LAYER, at, out);
        }
        // the texts fade with their anchors' alpha (`FUN_0008e120`; the open table takes it 0 to 1 over frames
        // 0–5, the close table back over 110–119)
        let anchors: Vec<([f32; 2], f32)> = d
            .texts
            .iter()
            .map(|&(anim, seg)| {
                let t = d.anims[anim].t;
                let at = ama.node_pos(anim, t, seg).unwrap_or([240.0, 136.0]);
                (at, ama.node_alpha(anim, t, seg).unwrap_or(1.0))
            })
            .collect();
        for (text, (at, alpha)) in texts.iter().zip(anchors) {
            let n = out.len();
            text_block(hud, data, r, text, menu::DIALOG_SIZE, at, out);
            for v in out[n..].iter_mut().flat_map(|d| d.0.iter_mut()) {
                v.col[3] *= alpha;
            }
        }
    }

    /// The button bar (`menu::bar_layout`): ID14131's strip, each button's icon and its label (system text group
    /// 0, size 14, right- and bottom-aligned on the bar's point, `FUN_000984e8`).
    fn bar_draws(
        hud: &mut Hud,
        data: &Data,
        r: &mut render::Renderer,
        labels: &[String],
        buttons: &[(usize, usize)],
        out: &mut Vec<SpriteDraw>,
    ) {
        let id = menu::BAR_FILE;
        hud.load(data, r, id);
        let eboot = &data.registry.0;
        let anims = menu::words(eboot, menu::BAR_ANIMS, 12);
        let ids = menu::words(eboot, menu::BAR_LABELS, 33);
        let texts: Vec<&str> = buttons
            .iter()
            .map(|&(_, l)| labels.get(ids[l] as usize).map_or("", |s| s.as_str()))
            .collect();
        let size = menu::BAR_SIZE;
        let label_w: Vec<f32> = texts.iter().map(|t| text_width(hud, data, t, size)).collect();
        let (ama, sizes) = &hud.files[&id];
        // an icon's width: its quad's (`FUN_0002b928` reads the node's rect)
        let icon_w: Vec<f32> = buttons
            .iter()
            .map(|&(b, _)| {
                let q = ama.quads(anims[b] as usize, 0.0);
                q.first().map_or(0.0, |q| {
                    let xs = q.corners.map(|c| c[0]);
                    xs.iter().fold(f32::MIN, |a, &x| a.max(x)) - xs.iter().fold(f32::MAX, |a, &x| a.min(x))
                })
            })
            .collect();
        // the start point: anim 12's, segment 13 (`FUN_000967bc`)
        let [x0, y0] = ama.node_pos(12, 0.0, 13).unwrap_or([476.0, 270.0]);
        let set = HUD_SET + id as usize;
        sprite_draws(ama, sizes, set, 0, 0.0, HUD_LAYER, [0.0; 2], out);
        let layout = menu::bar_layout(x0, &icon_w, &label_w);
        for (k, &(b, _)) in buttons.iter().enumerate() {
            sprite_draws(ama, sizes, set, anims[b] as usize, 0.0, HUD_LAYER, [layout[k].0, 0.0], out);
        }
        for (k, &(_, label)) in layout.iter().enumerate() {
            hud.text(data, r, texts[k], false, false, size, [label - label_w[k] / 2.0, y0], out);
        }
    }

    /// The game's story list page (`menu::StoryMenu`) in the window, stepped 30 times a second as the title.
    struct StoryScreen {
        page: menu::StoryMenu,
        hud: Hud,
        /// system text groups 1 (the descriptions) and 0 (the bar's labels)
        texts: Vec<String>,
        labels: Vec<String>,
        /// the dialog before a story and its texts, while it shows
        dialog: Option<(menu::Dialog, Vec<String>)>,
        start: Option<Instant>,
        steps: u32,
    }

    /// The description's size (`FUN_000a67c0`: 20, centred both ways on ID14151's segment 1).
    const STORY_DESC_SIZE: f32 = 20.0;

    impl StoryScreen {
        fn new(data: &Data, cursor: usize, progress: menu::Progress) -> StoryScreen {
            println!("story list");
            let counts = menu::STORY_FILES.map(|id| sprite::Ama(data.file(id)).anims());
            StoryScreen {
                page: menu::StoryMenu::new(&data.registry.0, counts, cursor, progress),
                hud: Hud::default(),
                texts: strings(&data.file(14266)),
                labels: strings(&data.file(14267)),
                dialog: None,
                start: None,
                steps: 0,
            }
        }

        /// ○: the dialog "<the story's name>を開始します。\nよろしいですか？" (group 0 text 103 + the story, then group
        /// 1 text 255; `FUN_0001909c`), はい's tone 4 (template 0x175B78).
        fn confirm(&mut self, data: &Data) {
            if self.page.confirm() {
                let name = self.labels.get(103 + self.page.cursor).map_or("", |s| s.as_str());
                let ask = self.texts.get(255).map_or("", |s| s.as_str());
                let texts = yes_no(format!("{name}{ask}"), &self.labels);
                self.dialog = Some((menu::Dialog::new(&data.registry.0, 4, menu::dialog_shows(&texts), false), texts));
                println!("dialog");
            }
        }

        /// Steps the page to now; its four files' shown animations (the cursor bar on its title), the
        /// description and the button bar.
        fn draws(&mut self, data: &Data, r: &mut render::Renderer, fading: bool) -> Vec<SpriteDraw> {
            for id in menu::STORY_FILES {
                self.hud.load(data, r, id);
            }
            self.hud.load(data, r, menu::DIALOG_FILE);
            let now = page_updates(&mut self.start, fading);
            let files = &self.hud.files;
            for _ in self.steps..now {
                // as the main menu's
                if take_answer(&mut self.dialog) == Some(true) {
                    self.page.play();
                }
                if self.dialog.as_ref().is_none_or(|(d, _)| !d.stepped) {
                    self.page
                        .step(|w, i| files[&menu::STORY_FILES[w]].0.len(i));
                }
                let boxes = &files[&menu::DIALOG_FILE].0;
                step_dialog(&mut self.dialog, boxes, &mut self.page.tones, &mut self.page.voices);
            }
            self.steps = self.steps.max(now);
            let mut out = vec![];
            for (w, id) in menu::STORY_FILES.into_iter().enumerate() {
                let (ama, sizes) = &self.hud.files[&id];
                for (i, a) in self.page.anims[w].iter().enumerate() {
                    if !a.shown() {
                        continue;
                    }
                    let at = if w == 3 && i == 0 {
                        let (anim, t, seg) = self.page.bar();
                        ama.node_pos(anim, t, seg).unwrap_or_default()
                    } else {
                        [0.0; 2]
                    };
                    let set = HUD_SET + id as usize;
                    sprite_draws(ama, sizes, set, i, a.t, HUD_LAYER, at, &mut out);
                }
            }
            let band = &self.hud.files[&menu::STORY_FILES[2]].0;
            let [x, y] = band
                .node_pos(0, self.page.anims[2][0].t, 1)
                .unwrap_or([240.0, 220.0]);
            if let Some(text) = self.texts.get(self.page.text()) {
                text_block(&mut self.hud, data, r, text, STORY_DESC_SIZE, [x, y], &mut out);
            }
            // while the dialog shows, the bar is its ○ 決定 ✕ 戻る (`FUN_0008b160`), drawn over it
            let buttons: &[(usize, usize)] = match &self.dialog {
                Some((d, texts)) if d.shown() => {
                    dialog_draws(&mut self.hud, data, r, d, texts, &mut out);
                    &menu::MAIN_BAR
                }
                _ => &menu::STORY_BAR,
            };
            if self.start.is_some() {
                bar_draws(&mut self.hud, data, r, &self.labels, buttons, &mut out);
            }
            out
        }
    }

    /// Where a story match's end leads (`FUN_00047df8`).
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Next {
        /// the story's battle (chapter, battle): the next after a win (sequence 21, `FUN_000170f8`, battle + 1),
        /// the same again after a loss (state 2)
        Battle(usize, usize),
        /// the story list on that story (sequence 11)
        Story(usize),
        /// the main menu (sequence 4)
        Main,
    }

    /// The list's row taken after the story battle `at`, as (chapter, battle) (`FUN_00047df8`). A win in chapter 0
    /// or in a chapter's battle 3 ends the story: the main menu whatever the row. Rows 0 and 1 play on (port-only:
    /// row 1's deck edit, sequence 22, is not in the engine, so it plays on as row 0); row 2 the story list, row 3
    /// the main menu.
    /// A win in the tutorial or in a chapter's battle 3: the game shows no list and goes to the main menu after its
    /// result pages (`FUN_00047df8`; seen after chapter 1's battle 3, test 93).
    fn ends_story((c, b): (usize, usize), won: bool) -> bool {
        won && (c == 0 || b == 3)
    }

    fn decide((c, b): (usize, usize), won: bool, row: usize) -> Next {
        if ends_story((c, b), won) {
            return Next::Main;
        }
        match row {
            0 | 1 => Next::Battle(c, if won { b + 1 } else { b }),
            2 => Next::Story(c),
            _ => Next::Main,
        }
    }

    #[test]
    fn decide_after_battle() {
        assert_eq!(decide((1, 0), true, 0), Next::Battle(1, 1));
        assert_eq!(decide((1, 2), false, 1), Next::Battle(1, 2));
        assert_eq!(decide((1, 3), true, 2), Next::Main);
        assert_eq!(decide((0, 0), true, 0), Next::Main);
        assert_eq!(decide((0, 0), false, 0), Next::Battle(0, 0));
        assert_eq!(decide((2, 1), false, 2), Next::Story(2));
        assert_eq!(decide((2, 1), true, 3), Next::Main);
        assert!(ends_story((1, 3), true) && ends_story((0, 0), true));
        assert!(!ends_story((1, 3), false) && !ends_story((1, 2), true));
    }

    /// After a story match: the list of what next (a 4-row dialog, `FUN_00046dd0`), and the yes/no before leaving
    /// the story (`FUN_00047ac4`), over the result page; stepped 30 times a second as the title. ✕ is V.
    struct After {
        /// the battle played, as (chapter, battle), and whether side 0 won
        at: (usize, usize),
        won: bool,
        /// the result page showing, which stays under the list; the black over it in sixths, and whether it goes
        page: result::Page,
        dark: u32,
        leaving: bool,
        /// the updates from the end of the fade to the page's first (3 seen on page 0xF, test 102; the three pages
        /// start by the same code: FUN_000464e8, FUN_000469b4, FUN_000473b4)
        hold: u32,
        /// the story's rank and its battles', and the doughnuts shown
        ranks: (usize, [usize; 4]),
        doughnuts: u32,
        /// system text groups 1 (the rows, the confirms) and 0 (はい, いいえ, the bar's labels)
        texts: Vec<String>,
        labels: Vec<String>,
        /// the dialog showing and its texts; `row` is the list's row its yes/no confirms, if it is one
        dialog: Option<(menu::Dialog, Vec<String>)>,
        row: Option<usize>,
        tones: Vec<i32>,
        voices: Vec<usize>,
        start: Instant,
        steps: u32,
        /// once decided: where to, and the fade to black's updates so far
        fade: Option<(Next, u32)>,
        next: Option<Next>,
    }

    impl After {
        /// `progress` already has the match in it.
        fn new(data: &Data, score: result::Score, progress: &menu::Progress) -> After {
            let c = score.at.0;
            println!("result page: {score:?}");
            After {
                at: score.at,
                won: score.won,
                page: After::open(data, result::Kind::Match, score),
                dark: 6,
                leaving: false,
                hold: 3,
                ranks: (progress.story_rank(c), progress.ranks[c]),
                doughnuts: progress.doughnuts.saturating_sub(result::doughnuts(&score)),
                texts: strings(&data.file(14266)),
                labels: strings(&data.file(14267)),
                dialog: None,
                row: None,
                tones: vec![],
                voices: vec![],
                start: now(),
                steps: 0,
                fade: None,
                next: None,
            }
        }

        fn open(data: &Data, kind: result::Kind, score: result::Score) -> result::Page {
            result::Page::new(kind, score, |id| sprite::Ama(data.file(id)).anims())
        }

        /// ○ on the page or its list.
        fn confirm(&mut self) {
            match &mut self.dialog {
                Some((d, _)) => d.confirm(),
                None if self.dark == 0 && self.hold == 0 => self.page.press(),
                None => {}
            }
        }

        /// One update of the page, which starts once it has faded in. A closed one leaves over 0.2 s of black for the
        /// story's own (after a chapter's battle 3) and page 0x12 (after a won story), else the list opens over it.
        /// shortcut: the game shows "Now Loading" between the pages; the engine's are loaded at once
        fn step_page(&mut self, data: &Data, hud: &Hud) {
            if self.leaving {
                self.dark += 1;
                if self.dark == 7 {
                    let kind = match self.page.kind {
                        result::Kind::Match if self.at.0 > 0 => result::Kind::Story(self.ranks.0, self.ranks.1),
                        _ => result::Kind::Next,
                    };
                    self.page = After::open(data, kind, self.page.score);
                    (self.dark, self.leaving, self.hold) = (6, false, 3);
                    println!("result page: {kind:?}");
                }
                return;
            }
            self.dark = self.dark.saturating_sub(1);
            if self.dark > 0 || self.page.closed {
                return;
            }
            if self.hold > 0 {
                self.hold -= 1;
                return;
            }
            let page = &mut self.page;
            let files = page.files.clone();
            page.step(|w, i| hud.files[&files[w]].0.len(i));
            if std::mem::take(&mut page.paid) {
                self.doughnuts = (self.doughnuts + result::doughnuts(&page.score)).min(9999);
            }
            if page.closed {
                self.close_page(data);
            }
        }

        fn close_page(&mut self, data: &Data) {
            match self.page.kind {
                result::Kind::Next => self.fade = Some((Next::Main, 0)),
                _ if ends_story(self.at, self.won) => self.leaving = true,
                _ => self.list(data),
            }
        }

        /// The page: its files' shown anims, the awards on their anchors (`FUN_000a3558`: size 12, a column), the
        /// button bar and over it the doughnuts and their count (`FUN_000a4db4`: size 14, × and four digits).
        fn draw_page(&self, hud: &mut Hud, data: &Data, r: &mut render::Renderer, out: &mut Vec<SpriteDraw>) {
            let page = &self.page;
            let bar = page.bar() && !page.closed;
            for (w, &id) in page.files.iter().enumerate() {
                if id == result::DOUGHNUTS {
                    if bar {
                        bar_draws(hud, data, r, &self.labels, &[(0, 0)], out);
                    }
                }
                let (ama, sizes) = &hud.files[&id];
                for (i, a) in page.anims[w].iter().enumerate().filter(|(_, a)| a.shown()) {
                    sprite_draws(ama, sizes, HUD_SET + id as usize, i, a.t, HUD_LAYER, [0.0; 2], out);
                }
            }
            if let result::Kind::Match = page.kind {
                for (text, anim, node) in page.awards() {
                    let a = &page.anims[2][anim];
                    let ama = &hud.files[&page.files[2]].0;
                    let (Some(at), alpha) = (ama.node_pos(anim, a.t, node), ama.node_alpha(anim, a.t, node)) else {
                        continue;
                    };
                    if a.play == menu::Play::Hidden {
                        continue;
                    }
                    let (n, text) = (out.len(), self.texts.get(text).map_or("", |s| s.as_str()));
                    hud.text(data, r, text, true, true, 12.0, at, out);
                    for v in out[n..].iter_mut().flat_map(|d| d.0.iter_mut()) {
                        v.col[3] *= alpha.unwrap_or(1.0);
                    }
                }
                let ama = &hud.files[&result::DOUGHNUTS].0;
                let [times, count] = [1, 2].map(|n| ama.node_pos(0, page.anims[3][0].t, n).unwrap_or_default());
                let mut put = |hud: &mut Hud, text: &str, [x, y]: [f32; 2]| {
                    let w = text_width(hud, data, text, 14.0);
                    // the game places it by its top left corner, a row's gap of 2 above its line box
                    hud.text(data, r, text, false, false, 14.0, [x + w / 2.0, y + 2.0 + 14.0], out);
                    w
                };
                put(hud, self.texts.get(330).map_or("×", |s| s.as_str()), times);
                let mut x = count[0];
                for d in format!("{:04}", self.doughnuts).chars() {
                    x += put(hud, d.encode_utf8(&mut [0; 4]), [x, count[1]]);
                }
            } else if bar {
                bar_draws(hud, data, r, &self.labels, &[(0, 0)], out);
            }
            if self.dark > 0 {
                out.push(screen_fill([0.0, 0.0, 0.0, (255 * self.dark.min(6) / 6) as f32 / 255.0]));
            }
        }

        /// The list (group 1): won 0xB0 次へ, 0xB1 語録選択して次へ; lost 0xB4 再戦する, 0xB5 語録選択して再戦する;
        /// then 0xB2 ストーリーセレクトへ戻る, 0xB3 メインメニューに戻る.
        fn list(&mut self, data: &Data) {
            let ids = if self.won { [0xB0, 0xB1, 0xB2, 0xB3] } else { [0xB4, 0xB5, 0xB2, 0xB3] };
            let rows = ids.map(|i| self.texts.get(i).cloned().unwrap_or_default());
            self.dialog = Some((menu::Dialog::list(&data.registry.0, menu::dialog_shows(&rows)), rows.to_vec()));
            self.row = None;
            println!("after battle: {}", if self.won { "won" } else { "lost" });
        }

        /// Steps to now: a list's row 2 or 3 asks first (group 1 texts 0xB7 and 0xB8, はい's tone 4, `FUN_00047ac4`);
        /// いいえ opens the list again (state 0xF, `FUN_000471c0`). Then the dialog, the button bar (○ 決定 for the
        /// list, as its open call's fifth word is 0; ○ 決定 ✕ 戻る for the yes/no, `FUN_0008b160`).
        fn draws(&mut self, hud: &mut Hud, data: &Data, r: &mut render::Renderer, out: &mut Vec<SpriteDraw>) {
            hud.load(data, r, menu::DIALOG_FILE);
            let now = updates(self.start);
            for _ in self.steps..now {
                for &id in &self.page.files {
                    hud.load(data, r, id);
                }
                self.step_page(data, hud);
                let boxes = &hud.files[&menu::DIALOG_FILE].0;
                step_dialog(&mut self.dialog, boxes, &mut self.tones, &mut self.voices);
                // FUN_00097270(0.2, 1): to black in 1 / (0.2 · 30) a step, then the next sequence
                // shortcut: the game fades back in over the battle, saves, and fades out again first (no saves here)
                // the fully black frame shows for one update before the switch, as in the game (test 93)
                if let Some((n, k)) = &mut self.fade {
                    *k += 1;
                    if *k == 7 {
                        self.next = Some(*n);
                    }
                }
            }
            self.steps = self.steps.max(now);
            let cursor = self.dialog.as_ref().map_or(0, |d| d.0.cursor);
            match (take_answer(&mut self.dialog), self.row) {
                // ✕ on rows 0 and 1 opens the list again, cursor on row 0 (state 0x11, `FUN_000471c0`, then 0xF);
                // on rows 2 and 3 it asks as ○ does (`FUN_00047ac4` reads only the row)
                (Some(false), None) if cursor < 2 => self.list(data),
                (Some(_), None) if cursor >= 2 => {
                    let message = self.texts.get(0xB5 + cursor).cloned().unwrap_or_default();
                    let texts = yes_no(message, &self.labels);
                    self.dialog = Some((menu::Dialog::new(&data.registry.0, 4, menu::dialog_shows(&texts), true), texts));
                    self.row = Some(cursor);
                    println!("dialog");
                }
                (Some(_), None) => self.fade = Some((decide(self.at, self.won, cursor), 0)),
                (Some(true), Some(row)) => self.fade = Some((decide(self.at, self.won, row), 0)),
                (Some(false), Some(_)) => self.list(data),
                (None, _) => {}
            }
            for &id in &self.page.files {
                hud.load(data, r, id);
            }
            self.draw_page(hud, data, r, out);
            if let Some((d, texts)) = &self.dialog
                && d.shown()
            {
                dialog_draws(hud, data, r, d, texts, out);
                let buttons: &[(usize, usize)] = if self.row.is_some() { &menu::MAIN_BAR } else { &[(0, 0)] };
                bar_draws(hud, data, r, &self.labels, buttons, out);
            }
            // the fade's black quad, alpha trunc(255 · level) (FUN_00005c8c, DAT_00174E00, draw priority 0x11), over
            // the battle once the list has closed
            if let Some((_, k)) = self.fade {
                out.push(screen_fill([0.0, 0.0, 0.0, (255 * k.min(6) / 6) as f32 / 255.0]));
            }
        }
    }

    /// The random state: --seed's, else a new one each time.
    fn seed(args: &Args) -> u32 {
        if args.seeded {
            return args.seed;
        }
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        t.map_or(1, |t| t.subsec_nanos() | 1)
    }

    /// A match in its own thread, played from the window. The scenes start with side 1's, the round's first
    /// attacker, as in render_battle. Without --seed each match draws from a new random state.
    pub fn start(args: &Args, data: &'static Data, arg: &str) -> Live {
        let (ev_tx, ev) = mpsc::channel();
        let (pick, pick_rx) = mpsc::channel();
        let (landed, landed_rx) = mpsc::channel();
        let seed = seed(args);
        let owned = arg.to_string();
        std::thread::spawn(move || {
            let mut me = Remote {
                ev: ev_tx.clone(),
                pick: pick_rx,
                landed: landed_rx,
            };
            let (_, won, awards) = data.battle(
                &owned,
                seed,
                &mut me,
                &mut |side, line, m, banner, input, cut| {
                    let _ = ev_tx.send(Ev::Show(side, line, m, banner, input, cut));
                },
            );
            let _ = ev_tx.send(Ev::End(won, awards));
        });
        Live {
            setup: battle::setup(&data.registry.0, arg),
            ev,
            pick,
            rng: battle::Rng(seed),
            speaker: 1,
            start: now(),
            done: 0,
            // the first round's title waits for nothing
            cut: true,
            line: (0, 0),
            next: None,
            chosen: None,
            short: None,
            text_over: false,
            coming: None,
            buttons: None,
            ask: None,
            cursor: 0,
            asked: None,
            turn: None,
            hand_tones: vec![],
            choosing: None,
            hud: Hud::default(),
            screen: hud::Shown::default(),
            shown: now(),
            stepped: 0,
            subtitle: (String::new(), -1),
            next_card: String::new(),
            rounds: 0,
            starts: false,
            banner: None,
            ended: None,
            quiet: true,
            clear: None,
            prompt: None,
            carried: None,
            landed,
            sent: false,
            played: 0,
            held: [false; 2],
            over: None,
            jingle: false,
            thought: 0,
            awards: 0,
        }
    }

    /// The tag of the BGM stream (stream 0 of `DAT_00176540`): the battle's BGM, the menus', the match's jingle
    /// and a movie's sound, one at a time
    const BGM: u32 = 2;
    /// and of the navigator's voice (stream 2)
    const VOICE: u32 = 3;

    /// A movie playing over the whole screen (`FUN_0007a784`), its frames shown at their own rate from its start.
    struct Playing {
        m: movie::Movie,
        start: Instant,
    }

    impl Playing {
        /// Starts the movie and its sound in row a, b, c of the movie table; None when the row has none. The sound
        /// takes the BGM stream, which stops at once (`FUN_0007a784`: `FUN_00032e38(.., 0, 0)`, `FUN_00032d18`).
        fn new(data: &Data, sound: Option<&audio::Output>, [a, b, c]: [usize; 3]) -> Option<Playing> {
            let (id, adx) = data.registry.movie(a, b, c)?;
            let m = movie::Movie::new(&data.ex(id))?;
            println!("movie {a},{b},{c}: ID{id:05}");
            if let Some(o) = sound {
                o.stop_tagged(BGM);
                if let Some(p) = adx.and_then(|s| audio::adx(&data.ex(s))) {
                    o.play_tagged(BGM, Arc::new(p));
                }
            }
            Some(Playing { m, start: now() })
        }

        /// The frame due now, as a sprite over the whole screen (the last one shown once the movie has ended).
        fn draw(&mut self, r: &mut render::Renderer) -> SpriteDraw {
            let due = (now().duration_since(self.start).as_secs_f64() * movie::FPS) as u32;
            if let Some(rgba) = self.m.up_to(due) {
                let texs = HashMap::from([(0, (self.m.width, self.m.height, rgba))]);
                r.add_sprite_textures(MOVIE_SET, &texs);
            }
            screen_quad(MOVIE_SET, HUD_LAYER)
        }
    }

    /// A fade of the whole screen over 6 updates, as the menus' sequences do: out as one closes
    /// (`FUN_00097270(0.2, c)`), in as the next opens (`FUN_0009724c(0.2, c)`); white for the title's (colour 0),
    /// else black (1). A quad of alpha trunc(255 · level), the level moving 1 / 6 an update (`FUN_00005c8c`; the
    /// steps checked live, test 93).
    struct Fade {
        white: bool,
        out: bool,
        start: Instant,
    }

    impl Fade {
        fn new(white: bool, out: bool) -> Fade {
            Fade { white, out, start: now() }
        }

        fn steps(&self) -> u32 {
            updates(self.start)
        }

        /// Over one update after its last level: the game shows the fully faded frame before it switches (test 93); the
        /// window usually draws it, but a frame slower than 1/30 s can skip it.
        fn done(&self) -> bool {
            self.steps() > 6
        }

        fn draw(&self) -> SpriteDraw {
            let k = if self.out { self.steps().min(6) } else { 6 - self.steps().min(6) };
            let c = if self.white { 1.0 } else { 0.0 };
            screen_fill([c, c, c, (255 * k / 6) as f32 / 255.0])
        }
    }

    /// What comes after the movies queued: the title page, a story battle (chapter, battle), or the result pages of
    /// one.
    #[derive(Clone, Copy)]
    enum Then {
        Title,
        Battle(usize, usize),
        After(result::Score),
    }

    /// The window and its surface.
    type Shown = (Arc<Window>, wgpu::Surface<'static>);

    /// The window: a free scene, a match (`live`), or the start screen (`menu`), which comes back after a match.
    struct App {
        args: Args,
        data: &'static Data,
        live: Option<Live>,
        menu: Option<Menu>,
        /// the game's title page, before the start screen
        title: Option<TitleScreen>,
        /// the game's logo page, after the title was left alone
        logo: Option<LogoScreen>,
        /// the title's and the logo page's navigator (`menu::navigator`), the random numbers that pick it and the
        /// voices, how often the main menu has opened, and when the voice playing ends
        navigator: usize,
        rng: battle::Rng,
        visits: u32,
        voice_end: Instant,
        /// the game's main menu, after the title
        main: Option<MainScreen>,
        /// the game's story list, from the main menu's ストーリーモード
        story: Option<StoryScreen>,
        /// the story battle a match was started from, as (chapter, battle), and the list after it
        story_back: Option<(usize, usize)>,
        after: Option<After>,
        /// the BGM list entry on the BGM stream, if any
        music: Option<usize>,
        /// the stories opened so far
        progress: menu::Progress,
        /// the arrow held, when, and how many times it has repeated
        arrow: Option<(KeyCode, Instant, u32)>,
        /// keys pressed or released, with when, not yet handed on: the game hands input to its pages and the
        /// battle 2 updates (2/30 s) after the pad sample that holds it (`FUN_000e7d20`; test 89)
        keys: std::collections::VecDeque<(Instant, KeyCode, bool)>,
        /// Esc was pressed: the window closes
        exit: bool,
        /// the movie playing, the movie table's rows still to play, and what comes after them
        playing: Option<Playing>,
        movies: std::collections::VecDeque<[usize; 3]>,
        then: Option<Then>,
        /// the screen fading, over everything
        fade: Option<Fade>,
        /// the sound device; silent with --background, none in `write`
        sound: Option<audio::Output>,
        /// the window and its surface: none in `write`
        state: Option<(
            Option<Shown>,
            render::Renderer,
            Scene,
            std::time::Instant,
        )>,
    }

    impl App {
        /// The scene behind what shows now: the match's, the chosen battle's on the start screen, else the one the
        /// options set up.
        fn scene(&mut self, r: &mut render::Renderer) -> Scene {
            if let Some(l) = &self.live {
                return battle_scene(&mut self.args, self.data, &l.setup, l.speaker, r);
            }
            if let Some(m) = &self.menu {
                let s = battle::setup(&self.data.registry.0, &m.battles[m.cursor].0);
                return battle_scene(&mut self.args, self.data, &s, 0, r);
            }
            Scene::build(&self.args, self.data, r)
        }

        /// Stops the sounds, and starts a match's BGM, looped, unless its round has yet to start it (Live::quiet).
        /// shortcut: the game fades what is left on the stream over 30 frames first (`FUN_00033fbc`)
        fn bgm(&mut self) {
            if let Some(o) = &self.sound {
                o.stop();
            }
            self.music = None;
            let live = self.live.as_ref().filter(|l| !l.quiet);
            self.play_music(live.and_then(|l| battle::bgm(&l.setup)));
        }

        /// Plays navigator voice `id` (`FUN_000ca10c`) in place of the one playing.
        /// shortcut: the save picks the main menu's and the story list's navigator (+0x11EC); a new game's is 0
        fn voice(&mut self, id: usize, navigator: usize) {
            let file = |e| self.data.registry.get(menu::VOICES[navigator], e);
            let files: Vec<u32> = menu::voice_entries(id, self.visits).map(file).filter(|&f| f != 0).collect();
            if files.is_empty() {
                return;
            }
            let file = files[self.rng.next() as usize % files.len()];
            match UPDATE.load(Relaxed) {
                u32::MAX => println!("voice {id:#x}: ID{file:05}"),
                n => println!("update {n}: voice {id:#x}: ID{file:05}"),
            }
            self.say(file);
        }

        /// Plays a voice's file in place of the one playing.
        fn say(&mut self, file: u32) {
            if let Some(p) = self.data.sound(&scene::Sound::File(file)) {
                let secs = p.samples.len() as f64 / p.channels as f64 / p.rate as f64;
                self.voice_end = now() + Duration::try_from_secs_f64(secs).unwrap_or_default();
                if let Some(o) = &self.sound {
                    o.stop_tagged(VOICE);
                    o.play_tagged(VOICE, p);
                }
            }
        }

        /// The main menu's page, counted for its greeting (`menu::voice_entries`).
        fn main_menu(&mut self) -> Option<MainScreen> {
            self.visits += 1;
            Some(MainScreen::new(self.data))
        }

        /// Plays entry `i` of the BGM list (registry category 29) on the BGM stream, unless it plays already.
        /// shortcut: whether the game restarts a track already playing is not read; a round's restart decodes the
        /// whole track again on this thread, about one frame's time
        fn play_music(&mut self, i: Option<usize>) {
            if self.music == i {
                return;
            }
            self.music = i;
            if let Some(o) = &self.sound {
                o.stop_tagged(BGM);
                let reg = |i| self.data.registry.get(29, i);
                if let Some(p) = i.and_then(|i| self.data.sound(&scene::Sound::File(reg(i)))) {
                    o.play_tagged(BGM, p);
                }
            }
        }

        /// The scene and sounds again for what shows now; the clock starts after the loading.
        fn reload(&mut self) {
            let Some((win, mut r, _, _)) = self.state.take() else {
                return;
            };
            let scene = self.scene(&mut r);
            self.bgm();
            self.state = Some((win, r, scene, now()));
        }

        /// A screen has closed: true once the screen has faded out (white or black), when the caller switches; the
        /// first call starts the fade, and the screen stays as it is until then.
        fn faded(&mut self, white: bool) -> bool {
            match &self.fade {
                Some(f) if f.out => f.done(),
                _ => {
                    self.fade = Some(Fade::new(white, true));
                    false
                }
            }
        }

        /// Queues the movies before what comes next: the title's (0, 0, 0; `FUN_0001ed94`, SEQ TITLE's state 0), a
        /// story battle's (chapter + 1, battle, 0; `FUN_00045b28`), and after a won story battle its own (chapter + 1,
        /// battle, 1; `FUN_00041e80`), then after a chapter's last battle the chapter's end (chapter + 1, 3, 2;
        /// `FUN_00041a08`). A row without a movie (the tutorial's end) plays nothing.
        /// FUN_00041e80's condition (setup mode 2, the word at +0x10's pointer 0) is taken as a win; the game played
        /// chapter 1's after-movies so, on wins only, the chapter's end after battle 3's, before the result pages
        /// (test 93). shortcut: the engine waits for Z on its 勝利 first, where the game plays them on its own
        fn queue(&mut self, then: Then) {
            self.movies = match then {
                Then::Title => [[0, 0, 0]].into(),
                Then::Battle(c, b) => [[c + 1, b, 0]].into(),
                // column 2 has a movie only in battle 3's row
                Then::After(result::Score { at: (c, b), won: true, .. }) => [[c + 1, b, 1], [c + 1, b, 2]].into(),
                Then::After(..) => [].into(),
            };
            self.then = Some(then);
        }

        /// A movie's end, or START (`skip`), which stops its sound too (`FUN_0007a8cc`; at its end the sound runs
        /// out, `FUN_0007a984`): the next movie queued, else what comes after them.
        fn next_movie(&mut self, skip: bool) {
            if let (true, Some(o)) = (skip, &self.sound) {
                o.stop_tagged(BGM);
            }
            self.playing = None;
            while let Some(row) = self.movies.pop_front() {
                self.playing = Playing::new(self.data, self.sound.as_ref(), row);
                if self.playing.is_some() {
                    self.music = None;
                    // the title's starts white and fades in over it (SEQ TITLE's states 0 and 2, `FUN_0001ef48`)
                    self.fade = (row == [0, 0, 0]).then(|| Fade::new(true, false));
                    return;
                }
            }
            match self.then.take() {
                Some(Then::Title) => self.title = Some(TitleScreen::new()),
                Some(Then::Battle(c, b)) => {
                    let arg = format!("{c}:{b}");
                    println!("battle {arg}");
                    self.live = Some(start(&self.args, self.data, &arg));
                    self.story_back = Some((c, b));
                    self.reload();
                }
                Some(Then::After(score)) => self.after = Some(After::new(self.data, score, &self.progress)),
                None => {}
            }
        }

        fn key(&mut self, k: KeyCode, down: bool) {
            // nothing takes keys while the screen fades out
            if self.fade.as_ref().is_some_and(|f| f.out) {
                self.exit |= down && k == KeyCode::Escape;
                return;
            }
            // a movie: Enter is START, which skips it (`FUN_0001efb4`, the battle's phase 2); the title's fades out to
            // white first, the movie still playing (SEQ TITLE's state 4, `FUN_0001f084`)
            if self.playing.is_some() || self.then.is_some() {
                match (down, k) {
                    // START is taken once the movie plays and has faded in (SEQ TITLE's state 3)
                    (true, KeyCode::Enter) if matches!(self.then, Some(Then::Title)) => {
                        if self.playing.is_some() && self.fade.is_none() {
                            self.fade = Some(Fade::new(true, true))
                        }
                    }
                    (true, KeyCode::Enter) => self.next_movie(true),
                    (true, KeyCode::Escape) => self.exit = true,
                    _ => {}
                }
                return;
            }
            // the logo page: Enter is START, Z is ○; the voice stops (`FUN_00092e08`)
            if let Some(l) = &mut self.logo {
                match (down, k) {
                    (true, KeyCode::Enter | KeyCode::KeyZ) => {
                        l.page.press();
                        self.voice_end = now();
                        if let Some(o) = &self.sound {
                            o.stop_tagged(VOICE);
                        }
                    }
                    (true, KeyCode::Escape) => self.exit = true,
                    _ => {}
                }
                return;
            }
            // the title: Enter is START, ↑/↓ choose, Z is ○
            if let Some(t) = &mut self.title {
                if down {
                    match k {
                        KeyCode::Enter => t.page.start(),
                        KeyCode::ArrowUp | KeyCode::ArrowDown => {
                            t.page.move_cursor(k == KeyCode::ArrowDown)
                        }
                        KeyCode::KeyZ => t.page.confirm(),
                        KeyCode::Escape => self.exit = true,
                        _ => {}
                    }
                }
                return;
            }
            // a dialog over the main menu or the story list: ↑/↓ choose, Z is ○, V is ✕
            let dialog = match (&mut self.main, &mut self.story) {
                (Some(m), _) => m.dialog.as_mut(),
                (_, Some(s)) => s.dialog.as_mut(),
                _ => None,
            };
            if let Some((d, _)) = dialog {
                if down {
                    match k {
                        KeyCode::ArrowUp | KeyCode::ArrowDown => d.move_cursor(k == KeyCode::ArrowDown),
                        KeyCode::KeyZ => d.confirm(),
                        KeyCode::KeyV => d.cancel(),
                        KeyCode::Escape => self.exit = true,
                        _ => {}
                    }
                }
                return;
            }
            // the main menu: ←/→ choose, Z is ○, V is ✕
            if let Some(m) = &mut self.main {
                if down {
                    match k {
                        KeyCode::ArrowLeft | KeyCode::ArrowRight => {
                            m.page.move_cursor(k == KeyCode::ArrowLeft)
                        }
                        KeyCode::KeyZ => {
                            if !m.page.confirm() && m.page.state == menu::MainState::Items {
                                println!("not in the engine yet: main menu item {}", m.page.cursor);
                            }
                        }
                        KeyCode::KeyV => m.cancel(self.data),
                        KeyCode::Escape => self.exit = true,
                        _ => {}
                    }
                }
                return;
            }
            // the story list: ←/→ choose, Z is ○, V is ✕, X is △
            if let Some(s) = &mut self.story {
                if down {
                    match k {
                        KeyCode::ArrowLeft | KeyCode::ArrowRight => {
                            s.page.move_cursor(k == KeyCode::ArrowLeft)
                        }
                        KeyCode::KeyZ => s.confirm(self.data),
                        KeyCode::KeyV => s.page.cancel(),
                        KeyCode::KeyX | KeyCode::KeyC => println!("not in the engine yet: 暦語録選択"),
                        KeyCode::Escape => self.exit = true,
                        _ => {}
                    }
                }
                return;
            }
            if let Some(l) = &mut self.live {
                // the list after a story match: ↑/↓ choose, Z is ○, V is ✕; no key reaches the match
                // until its choice has been taken, so a press between the answer and the next frame is not lost
                if let Some(a) = &mut self.after {
                    // Esc ends the program also while the list fades out
                    self.exit |= down && k == KeyCode::Escape;
                    if let (true, Some((d, _))) = (down, &mut a.dialog) {
                        match k {
                            KeyCode::ArrowUp | KeyCode::ArrowDown => d.move_cursor(k == KeyCode::ArrowDown),
                            KeyCode::KeyV => d.cancel(),
                            _ => {}
                        }
                    }
                    if down && k == KeyCode::KeyZ {
                        a.confirm();
                    }
                    return;
                }
                // Esc leaves the match; once it is over, Z goes back to the start screen, or after a story's match
                // opens the result pages
                // Z counts after a second of the result, so a Z still mashed for the last prompt does not skip it
                let done = l
                    .over
                    .is_some_and(|(_, t)| since(t) >= 1.0);
                let score = self.story_back.and_then(|at| l.score(at));
                if let (true, true, KeyCode::KeyZ, Some(score)) = (down, done, k, score) {
                    self.progress.add(&score);
                    return self.queue(Then::After(score));
                }
                let leave = down && (k == KeyCode::Escape || (done && k == KeyCode::KeyZ));
                if !leave {
                    if l.over.is_none() {
                        l.key(k, down);
                    }
                    return;
                }
                // a won story match opens the next story also when left with Esc (port-only path)
                if let Some(score) = score {
                    self.progress.add(&score);
                }
                // the battle thread ends at its next wait (left)
                self.live = None;
                // Esc from a story's match goes back to the story list, on that story (sequence 11 opened after a
                // battle, `FUN_00018bcc`; port-only: the game has no leaving a match)
                if let Some((c, _)) = self.story_back.take() {
                    self.story = Some(StoryScreen::new(self.data, c, self.progress));
                    return self.reload();
                }
                let data = self.data;
                let m = self.menu.get_or_insert_with(|| Menu::new(data));
                // its texts' textures were the match's since
                m.hud = Hud::default();
                println!("start screen");
                return self.reload();
            }
            let Some(m) = &mut self.menu else {
                // a lone --scene or --line: Esc closes the window
                self.exit |= down && k == KeyCode::Escape;
                return;
            };
            if !down {
                return;
            }
            let n = m.battles.len();
            match k {
                KeyCode::ArrowUp => m.cursor = (m.cursor + n - 1) % n,
                KeyCode::ArrowDown => m.cursor = (m.cursor + 1) % n,
                KeyCode::KeyZ | KeyCode::Enter => {
                    let arg = m.battles[m.cursor].0.clone();
                    println!("battle {arg}");
                    self.live = Some(start(&self.args, self.data, &arg));
                }
                KeyCode::Escape => { self.exit = true; return; }
                _ => return,
            }
            self.reload();
        }

        /// A key handed on 2 updates after it came, as the game's input reaches it (test 89); an arrow's repeats
        /// count from then.
        fn deliver(&mut self, k: KeyCode, down: bool) {
            let arrow = matches!(
                k,
                KeyCode::ArrowUp | KeyCode::ArrowDown | KeyCode::ArrowLeft | KeyCode::ArrowRight
            );
            if arrow && down {
                self.arrow = Some((k, now(), 0));
            } else if self.arrow.is_some_and(|a| a.0 == k) {
                self.arrow = None;
            }
            self.key(k, down);
        }

        fn redraw(&mut self) {
            // a movie reads the pad itself, with no 2 updates' delay (`FUN_0001efb4`, `FUN_00045b28`)
            while let Some(&(t, k, down)) = self.keys.front()
                && (updates(t) >= 2 || self.playing.is_some())
            {
                self.keys.pop_front();
                self.deliver(k, down);
                // Esc: nothing more runs; the event loop ends after this redraw
                if self.exit {
                    return;
                }
            }
            // an arrow held repeats in the menus on the game's 30 Hz frames 6, 9, 12… after the press (`DAT_0023f0a4`,
            // press plus repeat; ○, ✕ and the rest do not repeat). shortcut: the match's card choice and the
            // engine's start screen do not repeat; whether the game's card choice does is not yet known
            if let Some((k, t0, n)) = self.arrow
                && (self.title.is_some() || self.main.is_some() || self.story.is_some() || self.after.is_some())
            {
                let f = updates(t0);
                if f >= 6 && (f - 6) / 3 + 1 > n {
                    self.arrow = Some((k, t0, n + 1));
                    self.key(k, true);
                }
            }
            // START on the title's movie has faded to white: the movie stops and the page fades in from white (SEQ
            // TITLE's state 5, `FUN_0001f0fc`), 2 updates later than a screen that closes: `FUN_0001f084` stops the
            // movie, then state 5 waits for it (4 white frames in all, test 93)
            if matches!(self.then, Some(Then::Title)) && self.fade.as_ref().is_some_and(|f| f.out && f.steps() > 8) {
                self.next_movie(true);
                self.fade = Some(Fade::new(true, false));
            }
            // a screen that closes fades out over 6 updates first, and the menu that follows fades in from black
            // (`FUN_00097270(0.2, c)`, `FUN_0009724c(0.2, 1)`; the screens in between stay black until the menu
            // manager's vt+0x54 returns non-zero, `FUN_00015b64`, `FUN_00018c64`; the engine has no such hold). The
            // title page has closed on a choice, fading to white (`FUN_0001fa88`).
            // はじめから leads into the tutorial in the game (sequence 24, with its story scene and dialogs, not there
            // yet): its match. つづきから goes to the main menu (the game loads the save first; port-only: no saves
            // yet), and so does データインストール (port-only: not in the engine)
            if let Some(c) = self.title.as_ref().and_then(|t| t.page.chosen)
                && self.faded(true)
            {
                self.title = None;
                self.fade = None;
                if c == 0 {
                    self.queue(Then::Battle(0, 0));
                } else {
                    self.main = self.main_menu();
                    self.fade = Some(Fade::new(false, false));
                }
            } else if self.title.as_ref().is_some_and(|t| t.page.idle()) && self.faded(true) {
                // no choice for 60 s: the logo page, which fades itself, then the title again (`FUN_000156cc`)
                self.title = None;
                self.fade = None;
                self.logo = Some(LogoScreen::new());
                self.navigator = menu::navigator(&mut self.rng, self.navigator);
            }
            if self.logo.as_ref().is_some_and(|l| l.page.closed) {
                self.logo = None;
                self.queue(Then::Title);
            }
            // the main menu has closed: ✕ goes back to the title; シングルモード's ストーリーモード opens the story list
            // and フリー対戦モード goes to the engine's start screen (port-only: character select is not there yet)
            if let Some(res) = self.main.as_ref().and_then(|m| m.page.result)
                && self.faded(false)
            {
                self.main = None;
                self.fade = None;
                match res {
                    menu::MainResult::Back => self.queue(Then::Title),
                    menu::MainResult::Single(0) => {
                        self.story = Some(StoryScreen::new(self.data, 0, self.progress));
                        self.fade = Some(Fade::new(false, false));
                    }
                    menu::MainResult::Single(_) => println!("start screen"),
                }
            }
            // the story list has closed: a story plays its first battle; ✕ goes back to the main menu
            if let Some(res) = self.story.as_ref().and_then(|s| s.page.result)
                && self.faded(false)
            {
                self.progress = self.story.take().unwrap().page.progress;
                self.fade = None;
                match res {
                    menu::StoryResult::Story(c) => self.queue(Then::Battle(c, 0)),
                    menu::StoryResult::Back => {
                        self.main = self.main_menu();
                        self.fade = Some(Fade::new(false, false));
                    }
                }
            }
            // the list or the last page after a story match has decided: the story's next battle (or the same again),
            // the story list or the main menu
            if let Some(next) = self.after.as_ref().and_then(|a| a.next) {
                self.after = None;
                self.live = None;
                self.story_back = None;
                println!("after battle: {next:?}");
                // the After list has faded out itself; a menu fades in from black
                match next {
                    Next::Battle(c, b) => self.queue(Then::Battle(c, b)),
                    Next::Story(c) => self.story = Some(StoryScreen::new(self.data, c, self.progress)),
                    Next::Main => self.main = self.main_menu(),
                }
                // reloading stops the sounds: not under a movie
                if self.then.is_none() {
                    self.reload();
                }
                // after the reload, so its time is not taken from the fade
                self.fade = (self.story.is_some() || self.main.is_some()).then(|| Fade::new(false, false));
            }
            // movies queued and none playing, or the one playing has ended; not while START's fade to white runs, which
            // goes on to the page itself
            if self.then.is_some()
                && self.playing.as_ref().is_none_or(|p| p.m.ended)
                && !self.fade.as_ref().is_some_and(|f| f.out)
            {
                self.next_movie(false);
            }
            // the main menu's and the story list's BGM, entry 1 (`FUN_0009744c(0)` as each opens, `FUN_00033c28`)
            if self.playing.is_none() && (self.main.is_some() || self.story.is_some()) {
                self.play_music(Some(1));
            }
            // the battle's BGM fades out at a round's end and starts again with the next round (Live::quiet)
            let theme = self.live.as_ref().filter(|l| l.over.is_none());
            match theme.map(|l| (l.quiet, battle::bgm(&l.setup))) {
                Some((false, bgm)) => self.play_music(bgm),
                Some((true, _)) if self.music.take().is_some() => {
                    if let Some(o) = &self.sound {
                        o.fade_tagged(BGM);
                    }
                }
                _ => {}
            }
            // the match's end: entry 0x1A for side 0's win, else 0x1B (`FUN_00041534`, BGM 7 / 8)
            if let Some(l) = &mut self.live
                && let (Some((won, _)), false) = (l.over, l.jingle)
            {
                l.jingle = true;
                self.play_music(Some(if won[0] > won[1] { 0x1A } else { 0x1B }));
            }
            // the title's and the logo page's voices are the title navigator's, the others the save's
            let own = self.navigator;
            let said = [
                self.logo.as_mut().map(|l| (&mut l.page.voices, own)),
                self.title.as_mut().map(|t| (&mut t.page.voices, own)),
                self.main.as_mut().map(|m| (&mut m.page.voices, 0)),
                self.story.as_mut().map(|s| (&mut s.page.voices, 0)),
                self.after.as_mut().map(|a| (&mut a.voices, 0)),
            ];
            let said: Vec<(usize, usize)> = said
                .into_iter()
                .flatten()
                .flat_map(|(v, n)| v.drain(..).map(move |id| (id, n)))
                .collect();
            for (id, navigator) in said {
                self.voice(id, navigator);
            }
            for id in self.after.as_mut().map_or(vec![], |a| std::mem::take(&mut a.page.voices)) {
                self.voice(id, 0);
            }
            for id in self.after.as_mut().map_or(vec![], |a| std::mem::take(&mut a.page.streams)) {
                self.say(self.data.registry.get(0, id));
            }
            // a page starts on the fade in's last step (test 93)
            let fading = self.fade.as_ref().is_some_and(|f| f.steps() < 6);
            let speaking = now() < self.voice_end;
            let Some((win, r, scene, t0)) = &mut self.state else {
                return;
            };
            // scenes run one frame per game frame, 30 per second (docs/scene-opcodes.md)
            let f = match &mut self.live {
                Some(l) => l.frame(scene, self.data),
                None => scene.first + updates(*t0) as i32,
            };
            let frame = match win {
                None => None,
                Some((win, surface)) => match surface.get_current_texture() {
                    wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => Some(f),
                    _ => {
                        win.request_redraw();
                        return;
                    }
                },
            };
            scene.advance_to(self.data, f);
            // shortcut: a sound starts when the window draws its frame, so up to a frame late
            let mut tones = self.live.as_mut().map_or(vec![], |l| l.tones());
            if let Some(a) = &mut self.after {
                tones.append(&mut a.page.tones);
            }
            let tones = tones
                .into_iter()
                .map(|id| scene::Sound::Se { chr: None, id });
            let mut sys = self
                .title
                .as_mut()
                .map_or(vec![], |t| std::mem::take(&mut t.page.tones));
            if let Some(m) = &mut self.main {
                sys.append(&mut m.page.tones);
            }
            if let Some(s) = &mut self.story {
                sys.append(&mut s.page.tones);
            }
            if let Some(a) = &mut self.after {
                sys.append(&mut a.tones);
                sys.append(&mut a.page.sys);
            }
            let sys = sys.into_iter().map(scene::Sound::Sys);
            // the scene behind a movie still runs: its sounds are dropped, only the movie's own plays
            let quiet = self.playing.is_some();
            for s in scene.player.sounds.drain(..).chain(tones).chain(sys) {
                if win.is_none() && !quiet {
                    println!("update {}: {s:?}", UPDATE.load(Relaxed));
                }
                if !quiet && let (Some(o), Some(p)) = (&self.sound, self.data.sound(&s)) {
                    o.play(p);
                }
            }
            // side 0's choice: tone 3 from its start until a card is picked
            const CHOICE: u32 = 1;
            if let (Some(l), Some(o)) = (&mut self.live, &self.sound)
                && let Some(start) = l.choosing.take()
            {
                // stopped before a start too, so a choice that ends and restarts unseen never plays it twice
                o.stop_tagged(CHOICE);
                let tone = scene::Sound::Se { chr: None, id: 3 };
                if let Some(p) = start.then(|| self.data.sound(&tone)).flatten() {
                    o.play_tagged(CHOICE, p);
                }
            }
            let posed = scene.posed(f);
            // side 0's mashes in a wide window drive a class B meter: its presses after the first
            scene.player.mashes = self.live.as_ref().and_then(|l| l.prompt.as_ref()).map_or(0, |p| {
                let wide = matches!(&p.input, battle::Input::Press(press) if press.wide());
                if wide { p.hits.len().saturating_sub(1) as u32 } else { 0 }
            });
            let mut sprites = scene.sprites(self.data, r, f);
            if let Some(p) = &mut self.playing {
                sprites = vec![p.draw(r)];
            } else if let Some(l) = &mut self.live {
                sprites.extend(l.hud(self.data, r));
                if let Some(a) = &mut self.after {
                    a.draws(&mut l.hud, self.data, r, &mut sprites);
                }
            } else if let Some(l) = &mut self.logo {
                sprites.extend(l.draws(self.data, r, speaking));
            } else if let Some(t) = &mut self.title {
                sprites.extend(t.draws(self.data, r, fading));
            } else if let Some(m) = &mut self.main {
                sprites.extend(m.draws(self.data, r, fading));
            } else if let Some(s) = &mut self.story {
                sprites.extend(s.draws(self.data, r, fading));
            } else if let Some(m) = &mut self.menu {
                sprites.extend(m.draws(self.data, r));
            }
            // a fade in that is over is dropped
            if self.fade.as_ref().is_some_and(|f| !f.out && f.done()) {
                self.fade = None;
            }
            if let Some(f) = &self.fade {
                sprites.push(f.draw());
            }
            let view = scene.frame(f, &posed, &sprites);
            let (Some((win, _)), Some(frame)) = (win, frame) else {
                if UPDATE.load(Relaxed) < FROM.load(Relaxed) {
                    return;
                }
                let (w, h) = out_size(self.args.scale);
                let path = format!("{}/frame_{:05}.png", self.args.out, UPDATE.load(Relaxed));
                image::save_buffer(&path, &r.draw_to_image(&view, w, h), w, h, image::ColorType::Rgba8).unwrap();
                return;
            };
            let px = win.inner_size();
            r.draw(
                &view,
                &frame.texture.create_view(&Default::default()),
                px.width,
                px.height,
            );
            r.queue.present(frame);
            static FIRST: std::sync::Once = std::sync::Once::new();
            FIRST.call_once(|| super::status("first frame"));
            win.request_redraw();
        }
    }

    impl ApplicationHandler for App {
        fn resumed(&mut self, el: &ActiveEventLoop) {
            if self.state.is_some() {
                return;
            }
            let size =
                winit::dpi::LogicalSize::new(PSP_W * self.args.scale, PSP_H * self.args.scale);
            let mut attrs = Window::default_attributes()
                .with_title("Kamimashita Engine")
                .with_inner_size(size);
            if self.args.background {
                let left = el
                    .available_monitors()
                    .map(|m| m.position().x)
                    .min()
                    .unwrap_or(0);
                attrs = attrs
                    .with_active(false)
                    .with_position(winit::dpi::PhysicalPosition::new(left - 3000, 0));
            }
            let win = Arc::new(el.create_window(attrs).unwrap());
            let instance = wgpu::Instance::new(
                wgpu::InstanceDescriptor::new_without_display_handle_from_env(),
            );
            let surface = instance.create_surface(win.clone()).unwrap();
            let adapter =
                pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                    compatible_surface: Some(&surface),
                    ..Default::default()
                }))
                .expect("no GPU adapter");
            let (device, queue) =
                pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                    .expect("no GPU device");
            let caps = surface.get_capabilities(&adapter);
            let format = caps
                .formats
                .iter()
                .copied()
                .find(|f| !f.is_srgb())
                .unwrap_or(caps.formats[0]);
            let px = win.inner_size();
            surface.configure(
                &device,
                &wgpu::SurfaceConfiguration {
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                    format,
                    width: px.width,
                    height: px.height,
                    present_mode: wgpu::PresentMode::AutoVsync,
                    desired_maximum_frame_latency: 2,
                    alpha_mode: caps.alpha_modes[0],
                    color_space: Default::default(),
                    view_formats: vec![],
                },
            );
            let mut r = render::Renderer::new(device, queue, format);
            let volume = if self.args.background { 0.0 } else { 1.0 };
            self.sound = audio::Output::new(volume, self.args.sound_tap.is_some());
            let scene = self.scene(&mut r);
            self.bgm();
            // the clock starts after the device and the BGM are ready, so no frames are skipped for them
            self.state = Some((Some((win.clone(), surface)), r, scene, now()));
            win.request_redraw();
        }

        fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
            match event {
                WindowEvent::CloseRequested => el.exit(),
                // keys released while the window is in the background are not seen
                WindowEvent::Focused(false) => {
                    // keys still queued would come with no release after them
                    self.keys.clear();
                    self.arrow = None;
                    if let Some(l) = &mut self.live {
                        l.held = [false; 2];
                    }
                }
                WindowEvent::KeyboardInput { event, .. } if !event.repeat => {
                    if let PhysicalKey::Code(k) = event.physical_key {
                        self.keys.push_back((now(), k, event.state.is_pressed()));
                    }
                }
                WindowEvent::RedrawRequested => {
                    self.redraw();
                    if self.exit {
                        el.exit();
                    }
                }
                _ => {}
            }
        }
    }

    impl App {
        fn new(args: Args, data: &'static Data, live: Option<Live>) -> App {
            let menu = (args.menu || live.is_some()).then(|| Menu::new(data));
            let title_movie = args.menu && live.is_none();
            // 0 is a fixed point: `menu::navigator` would draw the same one for ever
            let mut rng = battle::Rng(seed(&args).max(1));
            let mut app = App {
                args,
                data,
                live,
                menu,
                title: None,
                logo: None,
                // 9 is no navigator, so any can be the first
                navigator: menu::navigator(&mut rng, 9),
                rng,
                visits: 0,
                voice_end: now(),
                main: None,
                story: None,
                story_back: None,
                after: None,
                music: None,
                progress: menu::Progress::default(),
                arrow: None,
                keys: Default::default(),
                exit: false,
                playing: None,
                movies: Default::default(),
                then: None,
                fade: None,
                sound: None,
                state: None,
            };
            if title_movie {
                app.queue(Then::Title);
            }
            app
        }
    }

    /// --keys: each press's update and the key that stands for its button.
    pub fn parse_keys(s: &str) -> Vec<(u32, KeyCode)> {
        let key = |button| match button {
            "start" => KeyCode::Enter,
            "circle" => KeyCode::KeyZ,
            "cross" => KeyCode::KeyV,
            "triangle" => KeyCode::KeyC,
            "square" => KeyCode::KeyX,
            "l" => KeyCode::KeyA,
            "r" => KeyCode::KeyS,
            "up" => KeyCode::ArrowUp,
            "down" => KeyCode::ArrowDown,
            "left" => KeyCode::ArrowLeft,
            "right" => KeyCode::ArrowRight,
            _ => panic!("--keys: unknown button {button}"),
        };
        s.split(',')
            .map(|k| k.split_once(':').expect("--keys UPDATE:BUTTON,..."))
            .map(|(at, button)| (at.parse().expect("--keys UPDATE:BUTTON,..."), key(button)))
            .collect()
    }

    #[test]
    fn keys_parse() {
        let want = vec![(120, KeyCode::Enter), (200, KeyCode::KeyZ)];
        assert_eq!(parse_keys("120:start,200:circle"), want);
    }

    /// --out with --menu, or with --battle and --window: the window's screens to `out`/frame_NNNNN.png, one a game
    /// update, with --keys' presses, each let go on the next update.
    pub fn write(mut args: Args, data: &'static Data, battle: Option<&str>) {
        let frames = args.frames.expect("the window's screens with --out need --frames");
        let keys = std::mem::take(&mut args.keys);
        FROM.store(std::mem::take(&mut args.start) as u32, Relaxed);
        // the same frames and voices each run
        args.seeded = true;
        std::fs::create_dir_all(&args.out).unwrap();
        UPDATE.store(0, Relaxed);
        let live = battle.map(|b| start(&args, data, b));
        let mut app = App::new(args, data, live);
        // a story's battle goes on to its result pages, as one chosen in the story list
        app.story_back = battle
            .and_then(|b| b.split_once(':'))
            .and_then(|(c, b)| Some((c.parse().ok()?, b.parse().ok()?)))
            .filter(|&(c, b)| c < menu::STORIES && b < 4);
        let (device, queue) = gpu();
        let mut r = render::Renderer::new(device, queue, wgpu::TextureFormat::Rgba8Unorm);
        let scene = app.scene(&mut r);
        app.state = Some((None, r, scene, now()));
        let mut n = 0;
        while n < frames && !app.exit {
            UPDATE.store(n, Relaxed);
            for &(at, k) in &keys {
                if n == at || n == at + 1 {
                    app.keys.push_back((now(), k, n == at));
                }
            }
            app.redraw();
            n += 1;
        }
        println!("{n} frames -> {}", app.args.out);
    }

    /// Opens the window: `live` is a match to play (--battle), else the start screen (--menu) or a free scene.
    /// After a match the start screen shows.
    pub fn run(args: Args, data: &'static Data, live: Option<Live>) {
        let el = EventLoop::new().unwrap();
        let mut app = App::new(args, data, live);
        el.run_app(&mut app).unwrap();
        if let (Some(path), Some(o)) = (&app.args.sound_tap, &app.sound) {
            let t = o.take_tap();
            // a path that cannot be written loses the tap, not the program's normal exit
            if let Err(e) = std::fs::write(path, audio::wav(t.rate, 2, &t.samples)) {
                eprintln!("sound tap: cannot write {path}: {e}");
            }
            let peak = t
                .samples
                .iter()
                .map(|s| s.unsigned_abs())
                .max()
                .unwrap_or(0);
            println!(
                "sound tap: {:.1} s at {} Hz, {} callbacks, {} gaps (longest {:.1} ms), slowest callback {:.2} ms, {} clipped, peak {peak}",
                t.samples.len() as f64 / 2.0 / t.rate.max(1) as f64,
                t.rate,
                t.callbacks,
                t.gaps,
                t.longest_gap * 1e3,
                t.slowest * 1e3,
                t.clipped,
            );
        }
        // the window has closed; a battle thread may still wait for a choice
        std::process::exit(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The game read from the ISO equals the patch tool's extraction: every file of rom.cpk byte for byte with the
    /// same extension, and the same names as tools/scripts/name_map.py. The EBOOT that the engine decrypts equals
    /// PPSSPP's dump (BAKE_EBOOT), which goes on past the ELF's end. Needs the game: run with BAKE_ISO,
    /// BAKE_EBOOT and BAKE_DATA (the patch tool's BakeData folder) set, `cargo test --release -- --ignored`.
    #[test]
    #[ignore]
    fn disc_matches_extraction() {
        let env = |k| std::env::var(k).unwrap_or_else(|_| panic!("{k} is not set"));
        let data = Data::load(&env("BAKE_ISO"), None);
        let dump = std::fs::read(env("BAKE_EBOOT")).unwrap();
        assert!(data.registry.0.len() > 2_000_000 && dump.starts_with(&data.registry.0));
        let dir = PathBuf::from(env("BAKE_DATA"));
        let mut n = 0;
        for e in std::fs::read_dir(dir.join("extract_CPK/rom"))
            .unwrap()
            .flatten()
        {
            let name = e.file_name().to_string_lossy().into_owned();
            let id: u32 = name[2..7].parse().unwrap();
            let d = data.file(id);
            assert_eq!(d, std::fs::read(e.path()).unwrap(), "{name}");
            assert_eq!(disc::ext(id, &d), &name[8..], "{name}");
            n += 1;
        }
        assert_eq!(n, data.rom.ids().count());
        let csv = std::fs::read_to_string(dir.join("work/names_rom.csv")).unwrap();
        let want: HashMap<String, u32> = csv
            .lines()
            .skip(1)
            .map(|l| {
                let f: Vec<_> = l.split(',').collect();
                (f[1].to_string(), f[0].parse().unwrap())
            })
            .collect();
        assert_eq!(data.names.len(), want.len());
        assert!(data.names == want);
    }
}
