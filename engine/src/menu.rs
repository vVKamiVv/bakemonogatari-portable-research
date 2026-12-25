// SPDX-License-Identifier: MPL-2.0
//! The game's menu pages. The menu manager (`FUN_00094bb8`) opens numbered pages (`FUN_00097c50`); a page plays
//! animations of its sprite files with `FUN_00093750` and steps them once a frame with `FUN_000934b0`. So far the
//! title page (page 1, `FUN_000a720c`, sprite file ID14157), opened by the title sequence (sequence 3,
//! `FUN_0001ebec`), the main menu page (page 2, `FUN_00098fd8`), the story list (page 13, `FUN_000a5af8`), the
//! yes/no dialog (page 22 of the dialog manager, `FUN_0008b31c`) and the button bar's layout (`FUN_000969cc`).

/// How a page plays one animation: `FUN_00093750`'s mode with its from / to frames (−1 = the animation's own
/// timing).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Play {
    /// mode 1: not drawn
    Hidden,
    /// mode 2: held at a frame, or (None) played from its start
    Hold(Option<f32>),
    /// mode 2 with −1 on an animation already playing: held on the frame it is on
    Keep,
    /// mode 3: frames from to to, looped
    Loop(f32, f32),
    /// mode 4: played once from `from` to `to` and held there, or (None) from the start to the animation's length
    Once(Option<(f32, f32)>),
    /// mode 5: as mode 4 but not drawn (a dialog's text anchors)
    Unseen(Option<(f32, f32)>),
}

/// One animation of a page's sprite file and its frame.
#[derive(Clone, Copy, Debug)]
pub struct Anim {
    pub play: Play,
    pub t: f32,
}

impl Default for Anim {
    fn default() -> Anim {
        Anim {
            play: Play::Hidden,
            t: 0.0,
        }
    }
}

impl Anim {
    /// `FUN_00093750`: the animation starts on its from frame.
    pub fn set(&mut self, play: Play) {
        self.play = play;
        self.t = match play {
            Play::Hold(Some(f))
            | Play::Loop(f, _)
            | Play::Once(Some((f, _)))
            | Play::Unseen(Some((f, _))) => f,
            Play::Keep => self.t,
            _ => 0.0,
        };
    }

    /// One frame (`FUN_000934b0`).
    pub fn step(&mut self) {
        match self.play {
            Play::Hidden | Play::Hold(Some(_)) | Play::Keep => {}
            Play::Hold(None) | Play::Once(None) | Play::Unseen(None) => self.t += 1.0,
            Play::Loop(from, to) => {
                self.t = if self.t + 1.0 > to {
                    from
                } else {
                    self.t + 1.0
                }
            }
            Play::Once(Some((_, to))) | Play::Unseen(Some((_, to))) => {
                self.t = (self.t + 1.0).min(to)
            }
        }
    }

    /// `FUN_00093b08`: a played-once animation is done at its to frame, or past its length (the root segment's
    /// longest non-looping track: the title's flash shows frames 1–12 of 12); the others count as done.
    pub fn done(&self, len: f32) -> bool {
        match self.play {
            Play::Once(Some((_, to))) | Play::Unseen(Some((_, to))) => self.t >= to,
            Play::Once(None) | Play::Unseen(None) => self.t > len,
            _ => true,
        }
    }

    pub fn shown(&self) -> bool {
        !matches!(self.play, Play::Hidden | Play::Unseen(_))
    }
}

/// The title page's sprite file: anim 0 the background and logo, 1 "press START button" (frames 0–35 fade in,
/// 35–80 loop), 2 its flash when START is pressed, 3 the cursor bar, 4 the three choices (frame 110 + n shows
/// choice n lit).
pub const TITLE_FILE: u32 = 14157;

/// What the title page does (its state at +0x80, `FUN_000a7958`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TitleState {
    /// "press START button" fading in (`FUN_000a76e8`), before `FUN_000a7624` sets state 0
    Opening,
    /// 0: waiting for START
    PressStart,
    /// 1: START's flash
    Flash,
    /// 2: the choices coming in
    MenuIn,
    /// 3: choosing
    Menu,
    /// 4: the chosen one's cursor bar going out; then the page closes
    Chosen,
}

/// The title page (page 1): `FUN_000a720c` and its methods (vtable 0x1962A8).
pub struct Title {
    pub anims: [Anim; 5],
    pub state: TitleState,
    /// 0 はじめから, 1 つづきから, 2 データインストール
    pub cursor: usize,
    /// the choice made, once the page has closed
    pub chosen: Option<usize>,
    /// `es_s_sys` tones to play
    pub tones: Vec<i32>,
    /// navigator voices to play (`voice_entries`)
    pub voices: Vec<usize>,
    /// updates since the page started
    age: u32,
}

/// The title's choices (anim 4's three rows).
const CHOICES: usize = 3;
/// The updates the title waits for a choice: its sequence counts 1800 down to −1 (`FUN_0001f928`) and closes the
/// page 2 updates later (the page's level 1/6 of white came 6 updates after the count's −1, test 93).
const TITLE_IDLE: u32 = 1802 + 2;

impl Title {
    /// The page as it opens: the logo playing and "press START button" fading in. `has_save` is the save check the
    /// page makes on load (`FUN_000a7344`, +0x88); it puts the cursor on つづきから.
    pub fn new(has_save: bool) -> Title {
        let mut anims = [Anim::default(); 5];
        anims[0].set(Play::Hold(None));
        anims[1].set(Play::Once(Some((0.0, 35.0))));
        Title {
            anims,
            state: TitleState::Opening,
            cursor: has_save as usize,
            chosen: None,
            tones: vec![],
            voices: vec![],
            age: 0,
        }
    }

    /// No choice was made in time: the logo page is next (sequence 2). Moving the cursor does not start the count
    /// again (test 93).
    pub fn idle(&self) -> bool {
        self.age >= TITLE_IDLE && self.chosen.is_none()
    }

    /// `FUN_000a7958`.
    fn set(&mut self, state: TitleState) {
        let a = &mut self.anims;
        match state {
            TitleState::Opening => {}
            TitleState::PressStart => a[1].set(Play::Loop(35.0, 80.0)),
            TitleState::Flash => {
                a[1].set(Play::Hidden);
                a[2].set(Play::Once(None));
            }
            TitleState::MenuIn => {
                a[2].set(Play::Hidden);
                a[3].set(Play::Once(Some((0.0, 15.0))));
                a[4].set(Play::Once(Some((0.0, 15.0))));
            }
            TitleState::Menu => {
                a[3].set(Play::Loop(20.0, 110.0));
                a[4].set(Play::Hold(Some(110.0 + self.cursor as f32)));
            }
            TitleState::Chosen => a[3].set(Play::Once(Some((200.0, 210.0)))),
        }
        self.state = state;
    }

    /// One frame (`FUN_000a74a4`; `FUN_000a7624` while opening). `len` is each animation's length.
    pub fn step(&mut self, len: impl Fn(usize) -> f32) {
        for a in &mut self.anims {
            a.step();
        }
        self.age += 1;
        let done = self.anims.iter().enumerate().all(|(i, a)| a.done(len(i)));
        match self.state {
            TitleState::Opening if done => {
                self.set(TitleState::PressStart);
                self.voices.push(2);
            }
            TitleState::Flash if done => self.set(TitleState::MenuIn),
            TitleState::MenuIn if done => self.set(TitleState::Menu),
            TitleState::Menu => self.anims[4].set(Play::Hold(Some(110.0 + self.cursor as f32))),
            TitleState::Chosen if done => self.chosen = Some(self.cursor),
            _ => {}
        }
    }

    /// START (`FUN_000a788c`): from "press START button" to the choices, with tone 7.
    pub fn start(&mut self) {
        if self.state == TitleState::PressStart {
            self.set(TitleState::Flash);
            self.tones.push(7);
        }
    }

    /// ↑ / ↓ (`FUN_000a77d8`, `FUN_000a7830`): the cursor wraps, with tone 0.
    pub fn move_cursor(&mut self, down: bool) {
        if self.state == TitleState::Menu {
            self.cursor = (self.cursor + if down { 1 } else { CHOICES - 1 }) % CHOICES;
            self.tones.push(0);
        }
    }

    /// ○ (`FUN_000a78dc`): the choice is made, with tone 7; the page closes when the bar's frames 200–210 are over.
    pub fn confirm(&mut self) {
        if self.state == TitleState::Menu {
            self.set(TitleState::Chosen);
            self.tones.push(7);
        }
    }

    /// Where the cursor bar (anim 3) is drawn: on anim 4's node 7 + cursor (`FUN_000a7b4c` with `FUN_0002b88c`).
    pub fn bar_node(&self) -> u32 {
        7 + self.cursor as u32
    }
}

/// The logo page's sprite file (page 0, `FUN_00092350`): anim 0 the white background, 1 the copyright notice (shown
/// at the game's first start only, `DAT_001792E8`), 2 BANDAI NAMCO Games, 3 BANPRESTO, 4 Dimps, 5 CRIWARE.
pub const LOGO_FILE: u32 = 14125;
const LOGOS: usize = 4;
/// The updates of its fades: 0.5 s (`FUN_00092698`)
const LOGO_FADE: u32 = 15;

/// The logo page: each logo fades in from white, stays 2 s (`FUN_00092ba0`) and fades out; the title's navigator
/// reads the first two out (voices 0 and 1), and they stay until that is over (`FUN_000927a0`, `FUN_000928b4`).
/// shortcut: the copyright notice is not shown; the engine starts at the title, not here
#[derive(Default)]
pub struct Logo {
    /// the logo showing, 0-3 (anim 2 + it)
    pub at: usize,
    /// the white over it, in steps of its fades: 15 is all white
    white: u32,
    out: bool,
    /// the updates left (+0x84)
    timer: i32,
    voiced: bool,
    pub closed: bool,
    pub voices: Vec<usize>,
}

impl Logo {
    pub fn new() -> Logo {
        let mut l = Logo::default();
        l.show(0);
        l.white = LOGO_FADE;
        l
    }

    /// `FUN_00092ba0`
    fn show(&mut self, at: usize) {
        (self.at, self.out, self.timer, self.voiced) = (at, false, 60, false);
    }

    /// How white the screen is, 0 to 1.
    pub fn level(&self) -> f32 {
        self.white as f32 / LOGO_FADE as f32
    }

    /// One update; `speaking` while the navigator's voice plays.
    pub fn step(&mut self, speaking: bool) {
        match (self.out, self.white) {
            (true, LOGO_FADE) if self.at + 1 == LOGOS => self.closed = true,
            (true, LOGO_FADE) => self.show(self.at + 1),
            (true, _) => self.white += 1,
            (false, 1..) => self.white -= 1,
            (false, 0) => {
                self.timer -= 1;
                if self.at < 2 {
                    if self.timer < 30 && !self.voiced {
                        self.voiced = true;
                        self.voices.push(self.at);
                    }
                    self.out = self.timer < 1 && !speaking;
                } else {
                    // these two test the count before taking one (`FUN_000929c8`, `FUN_00092a38`)
                    self.out = self.timer < 0;
                }
            }
        }
    }

    /// START or ○ (`FUN_00092e08`; `FUN_00092704`): ends a fade in, else shows the next logo at once, or ends the
    /// last one's time. The page takes no key before its first fade in is over, nor while it closes.
    pub fn press(&mut self) {
        let last = self.at + 1 == LOGOS;
        match (self.out, self.white) {
            (false, 1..) if self.at == 0 => {}
            (true, _) if last => {}
            (false, 1..) => self.white = 0,
            (false, 0) if last => self.timer = 0,
            _ => {
                self.show(self.at + 1);
                self.white = 0;
                // a voice due on this very update is not played over the next logo
                self.voices.clear();
            }
        }
    }
}

/// The registry category of each navigator's voices (`FUN_000ca20c`), by battle index.
pub const VOICES: [usize; 12] = [30, 31, 32, 34, 35, 33, 36, 39, 40, 30, 37, 38];

/// The entries navigator voice `id` is picked from, at random among those with a file (`FUN_000ca348`,
/// `FUN_000ca8dc`); the groups are those of the engine's screens. `visits` is how often the main menu has opened
/// (save +0x18): its greeting, voice 3, is entry 8 every 100th time.
/// shortcut: on December 24 and 25 the game greets with entry 9 or 10; the standard library has no local date
pub fn voice_entries(id: usize, visits: u32) -> std::ops::Range<usize> {
    match id {
        3 if visits.is_multiple_of(100) => 8..9,
        3 => 3..7,
        0xC | 0xF | 0x12 | 0x3A | 0x3D => id..id + 2,
        _ => id..id + 1,
    }
}

/// The title's navigator, picked anew each time the logo page opens (`FUN_000975c8`): not 9 and not the last one.
pub fn navigator(rng: &mut crate::battle::Rng, last: usize) -> usize {
    loop {
        let n = rng.next() as usize % VOICES.len();
        if n != 9 && n != last {
            return n;
        }
    }
}

/// A page's animation table (`FUN_0009fa94`): `n` 16-byte rows {s32 anim, s32 mode, f32 from, f32 to} at `addr`
/// in the EBOOT (file offset = address + 0xC0). Each row as `FUN_00093750` plays it.
pub fn table(eboot: &[u8], addr: usize, n: usize) -> Vec<(usize, Play)> {
    rows(eboot, addr, n, 16)
}

/// `table` with rows of `stride` bytes: the dialog box's are 20 (`FUN_00093958`, a fifth word not yet known).
fn rows(eboot: &[u8], addr: usize, n: usize, stride: usize) -> Vec<(usize, Play)> {
    let at = |o: usize| eboot[o..o + 4].try_into().unwrap();
    (0..n)
        .map(|k| addr + 0xC0 + stride * k)
        .map(|o| {
            let (anim, mode) = (i32::from_le_bytes(at(o)), i32::from_le_bytes(at(o + 4)));
            let (from, to) = (
                f32::from_le_bytes(at(o + 8)),
                f32::from_le_bytes(at(o + 12)),
            );
            let range = (from >= 0.0 && to >= 0.0).then_some((from, to));
            let play = match mode {
                2 if from >= 0.0 => Play::Hold(Some(from)),
                2 => Play::Keep,
                3 => range.map_or(Play::Hold(None), |(f, t)| Play::Loop(f, t)),
                4 => Play::Once(range),
                5 => Play::Unseen(range),
                _ => Play::Hidden,
            };
            (anim as usize, play)
        })
        .collect()
}

/// The main menu page's sprite files (page 2, `FUN_00098fd8`, loaded by `FUN_0009922c`): ID14197 the blue
/// background, ID14201 the header (frame 0 = メインメニュー), ID14203 the skyline, ID14199 the items, cursor bars,
/// sub-item columns and marks (78 animations).
pub const MAIN_FILES: [u32; 4] = [14197, 14201, 14203, 14199];

/// The main menu's animation tables (address, rows), applied to ID14199.
const INTRO: (usize, usize) = (0x1544A0, 16);
const IDLE: (usize, usize) = (0x1545A0, 16);
const LEAVE: (usize, usize) = (0x1546A0, 16);
const SINGLE_OPEN: (usize, usize) = (0x1547A0, 14);
const SINGLE_IDLE: (usize, usize) = (0x154880, 6);
const SINGLE_CHOSEN: (usize, usize) = (0x1549B0, 6);
const SINGLE_CLOSE: (usize, usize) = (0x1548E0, 10);

/// The eight items, right to left from x 390 (anims 2–9).
const ITEMS: usize = 8;
/// Each item's description, system text group 1 (ID14266): the level-0 list at 0x155D50.
const ITEM_TEXT: [usize; ITEMS] = [27, 29, 30, 31, 33, 35, 34, 36];
/// シングルモード's sub-items (ストーリーモード, フリー対戦モード; エクストラ needs a flag) and their texts (0x155D70).
const SINGLE_SUBS: usize = 2;
const SINGLE_TEXT: [usize; 3] = [37, 38, 39];
/// The sub-item cursor's node in シングルモード's column (anim 10): segment id 53 + the sub-cursor (table 0x179C68).
const SINGLE_NODE: u32 = 53;

/// What the main menu does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MainState {
    /// the items coming in (0x1544A0)
    Intro,
    /// choosing an item (level 0)
    Items,
    /// シングルモード opening (0x1547A0)
    Opening,
    /// choosing a sub-item (level 1)
    Subs,
    /// シングルモード closing (0x1548E0)
    Closing,
    /// the page going out (0x1546A0, or 0x1549B0 for a sub-item); then `result`
    Leaving,
}

/// How the main menu was left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MainResult {
    /// シングルモード's sub-item: 0 ストーリーモード (sequence 11), 1 フリー対戦モード (sequence 6)
    Single(usize),
    /// ✕: back to the title (sequence 3)
    Back,
}

/// The main menu page (page 2, `FUN_00098fd8`, vtable 0x1952F8): its items and シングルモード's sub-items. The
/// other items' screens are not in the engine (`confirm` refuses them).
pub struct MainMenu {
    /// ID14199's animations
    pub anims: Vec<Anim>,
    pub state: MainState,
    /// the item (0 シングルモード … 7 しのビューアー)
    pub cursor: usize,
    /// シングルモード's sub-item
    pub sub: usize,
    pub result: Option<MainResult>,
    /// `es_s_sys` tones to play
    pub tones: Vec<i32>,
    /// navigator voices to play (`voice_entries`)
    pub voices: Vec<usize>,
    tables: [Vec<(usize, Play)>; 7],
    leaving: Option<MainResult>,
    /// the table and state a key asked for: the page steps before it takes its input (`FUN_00099598`), so the
    /// table's first frame shows on that update (test 93)
    next: Option<(usize, MainState)>,
    /// the leave table is done (the page's flag +0x90)
    closed: bool,
}

impl MainMenu {
    /// The page as it starts (`FUN_00099684`): the intro table. `eboot` holds the tables.
    pub fn new(eboot: &[u8], anims: usize) -> MainMenu {
        let tables = [
            INTRO,
            IDLE,
            LEAVE,
            SINGLE_OPEN,
            SINGLE_IDLE,
            SINGLE_CHOSEN,
            SINGLE_CLOSE,
        ]
        .map(|(addr, n)| table(eboot, addr, n));
        let mut m = MainMenu {
            anims: vec![Anim::default(); anims],
            state: MainState::Intro,
            cursor: 0,
            sub: 0,
            result: None,
            tones: vec![],
            voices: vec![],
            tables,
            leaving: None,
            next: None,
            closed: false,
        };
        m.apply(0);
        m
    }

    /// `FUN_0009fa94`: the table's animations as its rows play them, the others hidden. Anim 11 (シングルモード's
    /// column with エクストラ) and the "new" marks (59–77) are left hidden: the flags that show them come from the
    /// save (`FUN_0009bdb4`, `FUN_0009bfd4`), and the engine has none.
    fn apply(&mut self, table: usize) {
        let rows = &self.tables[table];
        for (i, a) in self.anims.iter_mut().enumerate() {
            let row = rows
                .iter()
                .find(|r| r.0 == i)
                .filter(|_| i != 11 && !(59..=77).contains(&i));
            a.set(row.map_or(Play::Hidden, |r| r.1));
        }
    }

    /// One frame (`FUN_00099598`; `FUN_00099338` after the intro). `len` is each animation's length.
    pub fn step(&mut self, len: impl Fn(usize) -> f32) {
        for a in &mut self.anims {
            a.step();
        }
        let done = self.anims.iter().enumerate().all(|(i, a)| a.done(len(i)));
        match self.state {
            MainState::Intro | MainState::Closing if done => {
                // the greeting (`FUN_00099338`)
                if self.state == MainState::Intro {
                    self.voices.push(3);
                }
                self.apply(1);
                self.state = MainState::Items;
            }
            MainState::Opening if done => {
                self.apply(4);
                self.state = MainState::Subs;
            }
            // the flag it sets is read an update later (`FUN_000996e8`; test 93)
            MainState::Leaving if self.closed => self.result = self.leaving,
            MainState::Leaving => self.closed = done,
            _ => {}
        }
        // the cursor's item is held on frame 120, the others on 20 (`FUN_0009b2cc`, `FUN_0009b4cc`); the
        // sub-cursor's row of the column on 120 + the sub-cursor
        match self.state {
            MainState::Items => {
                for i in 0..ITEMS {
                    let f = if i == self.cursor { 120.0 } else { 20.0 };
                    self.anims[2 + i].set(Play::Hold(Some(f)));
                }
            }
            MainState::Subs => self.anims[10].set(Play::Hold(Some(120.0 + self.sub as f32))),
            _ => {}
        }
        if let Some((table, state)) = self.next.take() {
            self.apply(table);
            self.state = state;
        }
    }

    /// ← / → (`FUN_0009a658`, `FUN_0009a790`, `FUN_0009a6bc`, `FUN_0009a7f4`): ← adds one (the items run right to
    /// left), → takes one; both wrap, with tone 0.
    pub fn move_cursor(&mut self, left: bool) {
        let (c, n) = match self.state {
            _ if self.next.is_some() => return,
            MainState::Items => (&mut self.cursor, ITEMS),
            MainState::Subs => (&mut self.sub, SINGLE_SUBS),
            _ => return,
        };
        *c = (*c + if left { 1 } else { n - 1 }) % n;
        self.tones.push(0);
    }

    /// ○ (`FUN_0009d604`, `FUN_0009dac4`): シングルモード opens (tone 1); a sub-item is chosen (tone 4); each with
    /// its voice. False for an item whose screen the engine does not have.
    pub fn confirm(&mut self) -> bool {
        match self.state {
            _ if self.next.is_some() => return false,
            MainState::Items if self.cursor == 0 => {
                self.next = Some((3, MainState::Opening));
                self.sub = 0;
                self.tones.push(1);
                self.voices.push(0xC);
            }
            MainState::Subs => {
                self.next = Some((5, MainState::Leaving));
                self.leaving = Some(MainResult::Single(self.sub));
                self.tones.push(4);
                self.voices.push(0xF + 3 * self.sub);
            }
            _ => return false,
        }
        true
    }

    /// ✕, with tone 2: at the items the game asks タイトルに戻ります… (`FUN_0009a8c8`, a yes/no `Dialog`), so this
    /// returns true and `quit` leaves on はい; in シングルモード its column closes (`FUN_0009e744`).
    pub fn cancel(&mut self) -> bool {
        let ask = match self.state {
            _ if self.next.is_some() => return false,
            MainState::Items => true,
            MainState::Subs => {
                self.next = Some((6, MainState::Closing));
                false
            }
            _ => return false,
        };
        self.tones.push(2);
        ask
    }

    /// はい to the quit dialog (`FUN_0009a08c`): the page leaves (0x1546A0), back to the title, with voice 0x3D.
    pub fn quit(&mut self) {
        if self.state == MainState::Items {
            self.next = Some((2, MainState::Leaving));
            self.voices.push(0x3D);
            self.leaving = Some(MainResult::Back);
        }
    }

    /// The description shown (system text group 1): the item's from the fade in on, the sub-item's until its column
    /// has closed (`FUN_0009fef4`), and the last one while the page leaves (test 93).
    /// shortcut: a text the font has not made yet does not show. The game shows the sub-item's 6 updates after ○,
    /// the engine once the column is open (11); and after the intro the game makes the item's text again, gone for
    /// 36 updates (test 93)
    pub fn text(&self) -> Option<usize> {
        match (self.state, self.leaving) {
            (MainState::Opening, _) => None,
            (MainState::Subs | MainState::Closing, _)
            | (MainState::Leaving, Some(MainResult::Single(_))) => Some(SINGLE_TEXT[self.sub]),
            _ => Some(ITEM_TEXT[self.cursor]),
        }
    }

    /// Where the cursor bars are drawn: anim 0 on the cursor's item (its root, `FUN_0009aa3c`); anim 1 on the
    /// column's node 53 + the sub-cursor (`FUN_0009aae4`). As (anim to read, frame, node id or None for the root).
    pub fn bar(&self, anim: usize) -> Option<(usize, f32, Option<u32>)> {
        match anim {
            0 => Some((2 + self.cursor, self.anims[2 + self.cursor].t, None)),
            1 => Some((10, self.anims[10].t, Some(SINGLE_NODE + self.sub as u32))),
            _ => None,
        }
    }
}

/// `n` signed words at `addr` in the EBOOT (file offset = address + 0xC0).
pub fn words(eboot: &[u8], addr: usize, n: usize) -> Vec<i32> {
    (0..n)
        .map(|k| addr + 0xC0 + 4 * k)
        .map(|o| i32::from_le_bytes(eboot[o..o + 4].try_into().unwrap()))
        .collect()
}

/// The button bar along the bottom of the menus (`DAT_0017934c`, `FUN_00096008`): sprite file ID14131 (loaded by
/// `FUN_000984e8`), anim 0 the strip, then one icon anim per button (table 0x154310: ○ 1, ✕ 2, △ 4).
pub const BAR_FILE: u32 = 14131;
/// The bar's buttons and labels: each {button, label}, as `FUN_00096354` takes them. The main menu's
/// (`FUN_0009b05c`): ○ 決定, ✕ 戻る; the story list's (sequence 11, `FUN_00018d6c`): △ 暦語録選択, ○ 決定, ✕ 戻る.
pub const MAIN_BAR: [(usize, usize); 2] = [(0, 0), (1, 1)];
pub const STORY_BAR: [(usize, usize); 3] = [(3, 3), (0, 0), (1, 1)];
/// Button n's icon anim (12 words) and the labels' system text group 0 ids (33 words, `FUN_000984e8`).
pub const BAR_ANIMS: usize = 0x154310;
pub const BAR_LABELS: usize = 0x179718;
/// The labels' size (`FUN_00021828(14.0)`).
pub const BAR_SIZE: f32 = 14.0;

/// `FUN_000969cc`: where the bar's icons and labels go, from the last button to the first, leftwards from `start`
/// (anim 12's point, (476, 270)). Each label's right edge is at x, then x moves left by the label's width + 2; the
/// button's icon is placed there (its right edge), then x moves left by the icon's width + 6. As (icon anim's x
/// offset, label's right edge) per button, in the buttons' order.
pub fn bar_layout(start: f32, icon_w: &[f32], label_w: &[f32]) -> Vec<(f32, f32)> {
    let mut x = start;
    let mut out = vec![(0.0, 0.0); icon_w.len()];
    for k in (0..icon_w.len()).rev() {
        let label = x;
        x -= label_w[k] + 2.0;
        out[k] = (x, label);
        x -= icon_w[k] + 6.0;
    }
    out
}

/// The story list page's sprite files, in its widget order (page 13, `FUN_000a5af8`, loaded by `FUN_000a5c5c`):
/// ID14147 the green background (anim 0) and each story's animal (anims 1–5), ID14149 the ストーリー header, ID14151
/// the bottom band (anim 0, its segment 1 holds the description) and each story's skyline (anims 1–6), ID14145 the
/// cursor bar (anim 0), the titles (1–6), the "new" marks (7–12) and the rank stamps (13–18).
pub const STORY_FILES: [u32; 4] = [14147, 14149, 14151, 14145];

/// The story list's tables (address, rows), applied to ID14145 (`FUN_000a6ccc`).
const STORY_INTRO: (usize, usize) = (0x156330, 19);
const STORY_IDLE: (usize, usize) = (0x156200, 19);
const STORY_LEAVE: (usize, usize) = (0x156460, 19);
/// The stories: つばさチュートリアル, ひたぎクラブ, まよいマイマイ, するがモンキー, なでこスネイク, つばさキャット
/// (system text group 0, 103–108).
pub const STORIES: usize = 6;
/// Each story's description, system text group 1: 260 + the story (`FUN_000a67c0`).
const STORY_TEXT: usize = 260;

/// What the story list does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StoryState {
    /// the titles coming in (0x156330)
    Intro,
    /// choosing a story
    Items,
    /// the page going out (0x156460); then `result`
    Leaving,
}

/// How the story list was left (`FUN_00018e4c`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StoryResult {
    /// ○ on a story: the game asks first (`FUN_00019124`), then plays it from its first battle: setup +0x1C = the
    /// story, +0x24 = −1, and sequence 21 (`FUN_000193d0`)
    Story(usize),
    /// ✕: back to the main menu (sequence 4)
    Back,
}

/// The stories the save has opened and those still marked new (save +0x6078 bit n and 0x1221 + n). A new game
/// opens stories 0 and 1 (ID08353 entries 0 and 1, condition 0), with 1 new; chapter n's first win of its battle 3
/// opens story n + 1 (conditions 78, 86, 94, 102), new. shortcut: kept in memory only, until saves are in
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Progress {
    pub open: [bool; STORIES],
    pub new: [bool; STORIES],
    /// each story battle's rank (save +0x50) and the doughnuts (save +0x707C)
    pub ranks: [[usize; 4]; STORIES],
    pub doughnuts: u32,
}

impl Default for Progress {
    fn default() -> Progress {
        let mut p = Progress {
            open: [false; STORIES],
            new: [false; STORIES],
            ranks: [[0; 4]; STORIES],
            doughnuts: 0,
        };
        p.open[..2].fill(true);
        p.new[1] = true;
        p
    }
}

impl Progress {
    /// A finished story battle: a win keeps its rank and clears the later battles' (`FUN_000c3f74`).
    pub fn add(&mut self, s: &crate::result::Score) {
        self.doughnuts = (self.doughnuts + crate::result::doughnuts(s)).min(9999);
        if s.won {
            self.ranks[s.at.0][s.at.1..].fill(0);
            self.ranks[s.at.0][s.at.1] = s.rank;
            self.won(s.at);
        }
    }

    /// A story's rank once its battle 3 is won (`FUN_000c4074`), 2 to 5.
    pub fn story_rank(&self, c: usize) -> usize {
        match self.ranks[c].iter().map(|r| r.saturating_sub(1)).sum() {
            _ if c == 0 => 5,
            0..=7 => 2,
            8..=11 => 3,
            12..=15 => 4,
            _ => 5,
        }
    }

    /// A won story battle (chapter, battle).
    fn won(&mut self, (c, b): (usize, usize)) {
        if b == 3 && c + 1 < STORIES && !self.open[c + 1] {
            self.open[c + 1] = true;
            self.new[c + 1] = true;
        }
    }
}

/// The story list page (page 13, `FUN_000a5af8`, vtable 0x1960B8), opened by sequence 11 (`FUN_00018a64`).
pub struct StoryMenu {
    /// each widget's animations, in `STORY_FILES`' order
    pub anims: [Vec<Anim>; 4],
    pub state: StoryState,
    pub cursor: usize,
    pub result: Option<StoryResult>,
    /// `es_s_sys` tones to play
    pub tones: Vec<i32>,
    /// navigator voices to play (`voice_entries`)
    pub voices: Vec<usize>,
    tables: [Vec<(usize, Play)>; 3],
    leaving: Option<StoryResult>,
    pub progress: Progress,
}

impl StoryMenu {
    /// The page once loaded (`FUN_000a67c0`) and started (`FUN_000a5fd8`): the background on its frame, the
    /// header on frame 0, the band playing, then the intro table. `counts` is each file's number of animations.
    /// `cursor` is the story to start on (the game's, after a battle: setup +0x1C, `FUN_00018bcc`).
    pub fn new(eboot: &[u8], counts: [usize; 4], cursor: usize, progress: Progress) -> StoryMenu {
        let tables = [STORY_INTRO, STORY_IDLE, STORY_LEAVE].map(|(addr, n)| table(eboot, addr, n));
        // at least the tables' 19 anims, so a file with fewer draws nothing for the rest instead of panicking
        let mut anims = counts.map(|n| vec![Anim::default(); n.max(STORY_INTRO.1)]);
        anims[0][0].set(Play::Keep);
        anims[1][0].set(Play::Hold(Some(0.0)));
        anims[2][0].set(Play::Hold(None));
        let mut m = StoryMenu {
            anims,
            state: StoryState::Intro,
            cursor: if progress.open.get(cursor) == Some(&true) {
                cursor
            } else {
                0
            },
            result: None,
            tones: vec![],
            voices: vec![],
            tables,
            leaving: None,
            progress,
        };
        m.apply(0);
        m
    }

    /// `FUN_000a6ccc`: a table on ID14145, the anims it does not list hidden. The titles (1–6) show for a story
    /// the save has opened, the "new" marks (7–12) for a new one, the rank stamps (13–18) from its rank
    /// (`FUN_000a6640`). shortcut: the ranks kept since test 102 are not drawn here
    fn apply(&mut self, table: usize) {
        let rows = &self.tables[table];
        let p = self.progress;
        let shown = |i: usize| match i {
            0 => true,
            1..=6 => p.open[i - 1],
            7..=12 => p.new[i - 7],
            _ => false,
        };
        for (i, a) in self.anims[3].iter_mut().enumerate() {
            let row = rows.iter().find(|r| r.0 == i).filter(|_| shown(i));
            a.set(row.map_or(Play::Hidden, |r| r.1));
        }
    }

    /// `FUN_000a6478`: a story's animal (ID14147 anim n, none for the tutorial) and skyline (ID14151 anim n + 1)
    /// going out (frames 110–120 / 110–115) or coming in (0–10 / 0–11).
    fn scenery(&mut self, story: usize, coming: bool) {
        let (animal, skyline) = if coming {
            (Play::Once(Some((0.0, 10.0))), Play::Once(Some((0.0, 11.0))))
        } else {
            (
                Play::Once(Some((110.0, 120.0))),
                Play::Once(Some((110.0, 115.0))),
            )
        };
        if story > 0 {
            self.anims[0][story].set(animal);
        }
        self.anims[2][story + 1].set(skyline);
    }

    /// One frame (`FUN_000a5ec8`; `FUN_000a5d24` after the intro). `len(w, i)` is widget w's anim i's length.
    pub fn step(&mut self, len: impl Fn(usize, usize) -> f32) {
        for w in &mut self.anims {
            for a in w.iter_mut() {
                a.step();
            }
        }
        // the page waits on ID14145's anims only (`FUN_00093a8c` on widget 3)
        let done = self.anims[3]
            .iter()
            .enumerate()
            .all(|(i, a)| a.done(len(3, i)));
        // the titles' hold starts on the frame after the intro ends
        let items = self.state == StoryState::Items;
        match self.state {
            StoryState::Intro if done => {
                self.apply(1);
                self.scenery(self.cursor, true);
                self.state = StoryState::Items;
            }
            StoryState::Leaving if done => self.result = self.leaving,
            _ => {}
        }
        // `FUN_000a6310`: the cursor's title held on frame 120, the others on 20
        if items {
            for i in (0..STORIES).filter(|&i| self.progress.open[i]) {
                let f = if i == self.cursor { 120.0 } else { 20.0 };
                self.anims[3][1 + i].set(Play::Hold(Some(f)));
            }
        }
        // `FUN_000a602c`: the sequence closes the page after its update, so the leave table's first frame shows
        // (test 93)
        if self.state == StoryState::Items && self.leaving.is_some() {
            self.apply(2);
            self.state = StoryState::Leaving;
        }
    }

    /// ← / → (`FUN_000a60c8`, `FUN_000a6140`): ← adds one (the titles run right to left), → takes one; both wrap
    /// over the open stories, with tone 0; the old story's scenery goes out and the new one's comes in.
    pub fn move_cursor(&mut self, left: bool) {
        if !self.choosing() || !self.progress.open.contains(&true) {
            return;
        }
        let old = self.cursor;
        let step = if left { 1 } else { STORIES - 1 };
        self.cursor = (old + step) % STORIES;
        while !self.progress.open[self.cursor] {
            self.cursor = (self.cursor + step) % STORIES;
        }
        self.scenery(old, false);
        self.scenery(self.cursor, true);
        self.tones.push(0);
    }

    /// ○ (`FUN_000a6b60`): the story is chosen, with tone 1 and voice 0x66 + the story; true when the game then asks
    /// "…を開始します。よろしいですか？" (`FUN_00019124`, a yes/no `Dialog`), and `play` leaves on はい.
    pub fn confirm(&mut self) -> bool {
        let ok = self.choosing();
        if ok {
            self.tones.push(1);
            self.voices.push(0x66 + self.cursor);
        }
        ok
    }

    /// はい to the dialog: the page leaves for the story.
    pub fn play(&mut self) {
        // shortcut: when the game clears a story's new mark is not yet known; here, once it is played
        self.progress.new[self.cursor] = false;
        self.leave(StoryResult::Story(self.cursor));
    }

    /// ✕ (`FUN_000a6204`): back to the main menu, with tone 2.
    pub fn cancel(&mut self) {
        if self.choosing() {
            self.tones.push(2);
        }
        self.leave(StoryResult::Back);
    }

    /// Input is taken: a story is being chosen, and none has been.
    fn choosing(&self) -> bool {
        self.state == StoryState::Items && self.leaving.is_none()
    }

    /// The page closes: `step` plays the leave table.
    fn leave(&mut self, res: StoryResult) {
        if self.choosing() {
            self.leaving = Some(res);
        }
    }

    /// The description (system text group 1), always the cursor's story's (`FUN_000a5f58`).
    pub fn text(&self) -> usize {
        STORY_TEXT + self.cursor
    }

    /// Where the cursor bar (ID14145 anim 0) goes: the cursor's title (anim 1 + n), its segment 5 + 3n (table
    /// 0x17A390, `FUN_000a6310`). As (anim, frame, segment id).
    pub fn bar(&self) -> (usize, f32, u32) {
        let anim = 1 + self.cursor;
        (anim, self.anims[3][anim].t, 5 + 3 * self.cursor as u32)
    }
}

/// The dialog box (page 22, `FUN_0008b31c`, base `FUN_0008a534`, vtable 0x193F50) in its yes/no form (kind 4, with
/// group 0 texts 12 はい and 13 いいえ, which sets +0x90): sprite file ID14057 (`FUN_0008a2ec`), anim 0 the box, 1 the
/// "!" icon, 5 the cursor bar; its texts sit on anims 8, 9 and 10 (segments 13, 14, 15: the message, はい, いいえ),
/// size 16, centred (`FUN_0008d684`). The screen behind is whitened (`FUN_0008a6dc`: a 480 × 272 rectangle,
/// 0xC0FFFFFF) and the button bar shows ○ 決定 ✕ 戻る while it is open (`FUN_0008b160`).
pub const DIALOG_FILE: u32 = 14057;
/// Its tables (`FUN_0008ae14`, `FUN_0008af20`): 29 rows of 20 bytes.
const DIALOG_OPEN: (usize, usize) = (0x178970, 29);
const DIALOG_CLOSE: (usize, usize) = (0x178C90, 29);
/// The texts' anchors (`FUN_0008e120`), as (anim, segment id): the yes/no form's message, はい and いいえ (kind 4)
const YES_NO_TEXTS: [(usize, u32); 3] = [(8, 13), (9, 14), (10, 15)];
/// and the 4-row list's rows (kind 9, no message; the battle end's choices, `FUN_00046dd0`).
const LIST_TEXTS: [(usize, u32); 4] = [(19, 24), (20, 25), (21, 26), (22, 27)];
/// The text size (`FUN_00021828(16.0)`).
pub const DIALOG_SIZE: f32 = 16.0;

/// The updates a dialog with these texts shows nothing for: the font makes its texts first (`FUN_0008cff4` state 1
/// waits on its text object, then starts the open table with tone 3). shortcut: the update of its press and one more
/// for every 3 characters, a fit to test 93's pictures, which are 2 updates behind their stops: exact for the main
/// menu's quit dialog (44 characters, 15 after the press's update, 3 of 3 runs) and the story list's (26, 9), one
/// short for its 続きから dialog (14, 6); the lists after a story battle (32 and 36) took 15 and 16 over the result
/// page, so the engine's show about 4 updates sooner. Until the font renderer's pace is read
pub fn dialog_shows(texts: &[String]) -> u32 {
    let n: usize = texts
        .iter()
        .map(|t| t.chars().filter(|&c| c != '\n').count())
        .sum();
    1 + n.div_ceil(3) as u32
}

/// What the dialog box does (its state +0x84, `FUN_0008cff4`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DialogState {
    /// 1: nothing drawn while the texts are made; the updates left
    Waiting(u32),
    /// 2: the open table playing (tone 3 as it starts)
    Opening,
    /// 4: choosing
    Choosing,
    /// 5: the close table playing; then `answer`
    Closing,
}

/// A dialog box: yes/no (kind 4) or a list of 4 rows (kind 9). Both play the same tables (`FUN_0008ae14` takes
/// one table for kinds 3-11); the kind only picks the texts' anchors and the rows.
pub struct Dialog {
    /// ID14057's animations
    pub anims: Vec<Anim>,
    pub state: DialogState,
    /// the row: for yes/no 0 はい, 1 いいえ, and it starts on いいえ (the open call's cursor word is 1 for every
    /// yes/no caller read: `FUN_000954c0`'s argument in the main menu's quit and the battle end's `FUN_00047ac4`,
    /// the template's third word in the story's `FUN_00019124`); the list starts on row 0 (`FUN_00046dd0`)
    pub cursor: usize,
    /// once closed: true for はい, or for a list's row (the row is `cursor`)
    pub answer: Option<bool>,
    /// the texts' anchors (anim, segment id): the message's, if any, then the rows'
    pub texts: &'static [(usize, u32)],
    rows: usize,
    list: bool,
    /// `es_s_sys` tones to play
    pub tones: Vec<i32>,
    /// navigator voices to play (`voice_entries`)
    pub voices: Vec<usize>,
    /// asks with voice 0x3A once open: the open call's word (+0x9C), set for the main menu's quit and the battle
    /// end's confirms, clear in the story's template
    voice: bool,
    /// はい's tone: the row's sound (4 in the story's template 0x175B78), else 1 (`FUN_0008ac50`)
    yes_tone: i32,
    open: Vec<(usize, Play)>,
    close: Vec<(usize, Play)>,
    chosen: Option<bool>,
    /// it has had its first update: the page behind it stands still from then on (test 93: the page still moved on
    /// the update of the dialog's key, at the main menu's quit and in the story list)
    pub stepped: bool,
}

impl Dialog {
    /// The yes/no dialog as it opens (`FUN_0008d214`, `FUN_0008ae14`), shown after `shows` updates; `voice`: it asks
    /// aloud.
    pub fn new(eboot: &[u8], yes_tone: i32, shows: u32, voice: bool) -> Dialog {
        Dialog {
            voice,
            ..Dialog::open(eboot, &YES_NO_TEXTS, 1, yes_tone, shows)
        }
    }

    /// The 4-row list as it opens; a row's tone is 1 (its sixth word is 0, `FUN_0008ac50`).
    pub fn list(eboot: &[u8], shows: u32) -> Dialog {
        Dialog::open(eboot, &LIST_TEXTS, 0, 1, shows)
    }

    fn open(
        eboot: &[u8],
        texts: &'static [(usize, u32)],
        cursor: usize,
        yes_tone: i32,
        shows: u32,
    ) -> Dialog {
        let list = texts.len() == LIST_TEXTS.len();
        let mut d = Dialog {
            // the tables reach anim 38; ID14057's further anims, if any, are hidden (`FUN_00093958`)
            anims: vec![Anim::default(); 39],
            state: DialogState::Waiting(shows),
            cursor,
            answer: None,
            texts,
            rows: if list { 4 } else { 2 },
            list,
            tones: vec![],
            voices: vec![],
            voice: false,
            yes_tone,
            open: vec![],
            close: rows(eboot, DIALOG_CLOSE.0, DIALOG_CLOSE.1, 20),
            chosen: None,
            stepped: false,
        };
        let mut open = rows(eboot, DIALOG_OPEN.0, DIALOG_OPEN.1, 20);
        // the "!" icon's row: mode 4 when +0x98 is set, else 1; the open call always sets it (`FUN_0008a7a0`
        // passes 1 as the eighth word, `FUN_0008d214` stores it)
        if let Some(r) = open.iter_mut().find(|r| r.0 == 1) {
            r.1 = Play::Once(Some((0.0, 10.0)));
        }
        d.open = open;
        if shows == 0 {
            d.show();
        }
        d
    }

    /// The texts are made (`FUN_0008cff4` state 1 → 2): the open table starts, with tone 3.
    fn show(&mut self) {
        let open = std::mem::take(&mut self.open);
        self.apply(&open);
        self.state = DialogState::Opening;
        self.tones.push(3);
    }

    /// Drawn: not while its texts are made, nor once it has closed.
    pub fn shown(&self) -> bool {
        !matches!(self.state, DialogState::Waiting(_)) && self.answer.is_none()
    }

    /// Input is taken: a row is being chosen, and none has been.
    fn choosing(&self) -> bool {
        self.state == DialogState::Choosing && self.chosen.is_none()
    }

    /// `FUN_00093958`: the rows' anims as they say, the others hidden.
    fn apply(&mut self, rows: &[(usize, Play)]) {
        for (i, a) in self.anims.iter_mut().enumerate() {
            a.set(rows.iter().find(|r| r.0 == i).map_or(Play::Hidden, |r| r.1));
        }
    }

    /// One frame. `len` is each anim's length.
    pub fn step(&mut self, len: impl Fn(usize) -> f32) {
        self.stepped = true;
        for a in &mut self.anims {
            a.step();
        }
        let done = self.anims.iter().enumerate().all(|(i, a)| a.done(len(i)));
        match self.state {
            DialogState::Waiting(n) if n <= 1 => self.show(),
            DialogState::Waiting(n) => self.state = DialogState::Waiting(n - 1),
            DialogState::Opening if done => {
                self.state = DialogState::Choosing;
                if self.voice {
                    self.voices.push(0x3A);
                }
            }
            DialogState::Closing if done => self.answer = self.chosen,
            // the box steps before it takes its input (`FUN_0008cff4`), so the close table (`FUN_0008a7f4`,
            // `FUN_0008af20`) shows its first frame on that update (test 93)
            DialogState::Choosing if self.chosen.is_some() => {
                let close = std::mem::take(&mut self.close);
                self.apply(&close);
                self.state = DialogState::Closing;
            }
            _ => {}
        }
    }

    /// ↑ / ↓ (`FUN_0008ab50`, `FUN_0008abcc`): the cursor wraps over the rows, with tone 0.
    pub fn move_cursor(&mut self, down: bool) {
        if self.choosing() {
            self.cursor = (self.cursor + if down { 1 } else { self.rows - 1 }) % self.rows;
            self.tones.push(0);
        }
    }

    /// ○ (`FUN_0008ac50`): はい or a list's row with its tone; いいえ with tone 2 and counted as cancelled
    /// (`FUN_0008a91c`).
    pub fn confirm(&mut self) {
        let yes = self.list || self.cursor == 0;
        self.close(yes, if yes { self.yes_tone } else { 2 });
    }

    /// ✕ (`FUN_0008ad68`, which refuses only kinds 0 and 2): cancelled, with tone 2; a list too
    pub fn cancel(&mut self) {
        self.close(false, 2);
    }

    /// The row is chosen: `step` plays the close table, as the dialog manager starts it on the first update with an
    /// answer (`FUN_00095320` → vt+0x1D4).
    fn close(&mut self, yes: bool, tone: i32) {
        if self.choosing() {
            self.chosen = Some(yes);
            self.tones.push(tone);
        }
    }

    /// Where the cursor bar (anim 5) goes: down by the chosen row's anchor's y (`FUN_0008d524`: yes/no anim
    /// cursor + 9, segment cursor + 14; the list anim cursor + 19, segment cursor + 24). As (anim, segment id).
    pub fn bar(&self) -> (usize, u32) {
        self.texts[self.texts.len() - self.rows + self.cursor]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A win keeps its rank and clears the later battles', a loss changes nothing.
    #[test]
    fn progress_keeps_ranks() {
        let mut p = Progress::default();
        let mut play = |b, won, rank| {
            p.add(&crate::result::Score {
                at: (1, b),
                won,
                rank,
                ..Default::default()
            });
            (p.ranks[1], p.story_rank(1))
        };
        play(0, true, 2);
        play(1, true, 4);
        play(2, true, 4);
        // test 93: 可 優 優 優 is a 良
        assert_eq!(play(3, true, 4), ([2, 4, 4, 4], 3));
        assert_eq!(play(3, false, 1).0, [2, 4, 4, 4]);
        assert_eq!(play(1, true, 5).0, [2, 5, 0, 0]);
        assert!(p.open[2] && p.new[2]);
        p.doughnuts = 9999;
        p.add(&crate::result::Score {
            won: true,
            rank: 5,
            ..Default::default()
        });
        assert_eq!(p.doughnuts, 9999);
    }

    /// An EBOOT holding a page's tables: each row {anim, mode, from, to}.
    fn eboot(tables: &[((usize, usize), &[(i32, i32, f32, f32)])]) -> Vec<u8> {
        let mut d = vec![0u8; 0x157000];
        for ((addr, _), rows) in tables {
            for (k, r) in rows.iter().enumerate() {
                let o = addr + 0xC0 + 16 * k;
                d[o..o + 4].copy_from_slice(&r.0.to_le_bytes());
                d[o + 4..o + 8].copy_from_slice(&r.1.to_le_bytes());
                d[o + 8..o + 12].copy_from_slice(&r.2.to_le_bytes());
                d[o + 12..o + 16].copy_from_slice(&r.3.to_le_bytes());
            }
        }
        d
    }

    #[test]
    fn story_unlocks() {
        let mut p = Progress::default();
        assert_eq!(
            (p.open, p.new),
            (
                [true, true, false, false, false, false],
                [false, true, false, false, false, false]
            )
        );
        p.won((1, 2));
        assert!(!p.open[2]);
        p.won((1, 3));
        assert!(p.open[2] && p.new[2]);
        p.won((5, 3));
        // the cursor skips the closed stories both ways
        let mut m = StoryMenu::new(&eboot(&[]), [19; 4], 4, p);
        assert_eq!(m.cursor, 0);
        m.state = StoryState::Items;
        m.move_cursor(false);
        assert_eq!(m.cursor, 2);
        m.move_cursor(true);
        assert_eq!(m.cursor, 0);
        m.play();
        assert!(m.progress.new[0..2] == [false, true]);
    }

    #[test]
    fn main_menu_flow() {
        // the game's rows, shortened to the anims the flow needs
        let d = eboot(&[
            (
                INTRO,
                &[(0, 4, 0.0, 11.0), (2, 4, 0.0, 11.0), (59, 4, 0.0, 11.0)],
            ),
            (
                IDLE,
                &[(0, 3, 20.0, 80.0), (2, 2, 20.0, -1.0), (3, 2, 20.0, -1.0)],
            ),
            (LEAVE, &[(0, 4, 110.0, 119.0), (2, 4, 110.0, 119.0)]),
            (
                SINGLE_OPEN,
                &[
                    (1, 4, 0.0, 11.0),
                    (2, 4, 215.0, 218.0),
                    (10, 4, 0.0, 8.0),
                    (11, 4, 0.0, 8.0),
                ],
            ),
            (SINGLE_IDLE, &[(1, 3, 20.0, 110.0), (10, 2, -1.0, -1.0)]),
            (
                SINGLE_CHOSEN,
                &[(1, 4, 110.0, 119.0), (10, 4, 110.0, 119.0)],
            ),
            (SINGLE_CLOSE, &[(2, 4, 225.0, 235.0), (10, 4, 210.0, 220.0)]),
        ]);
        let len = |_| 300.0;
        let mut m = MainMenu::new(&d, 78);
        // the "new" mark stays hidden (no save)
        assert!(!m.anims[59].shown());
        for _ in 0..11 {
            assert_eq!(m.text(), Some(27));
            m.step(len);
        }
        assert_eq!((m.state, m.voices.as_slice()), (MainState::Items, &[3][..]));
        assert_eq!(
            (m.anims[0].play, m.anims[2].t, m.anims[3].t),
            (Play::Loop(20.0, 80.0), 120.0, 20.0)
        );
        assert_eq!(m.text(), Some(27));
        // → from シングルモード wraps to しのビューアー; ← comes back; 通信対戦 is refused
        m.move_cursor(false);
        m.step(len);
        assert_eq!(
            (m.cursor, m.anims[9].t, m.anims[2].t, m.text()),
            (7, 120.0, 20.0, Some(36))
        );
        m.move_cursor(true);
        m.move_cursor(true);
        assert!(!m.confirm());
        m.move_cursor(false);
        assert!(m.confirm());
        // one key an update; the table's first frame shows on the key's update
        assert!(!m.confirm() && !m.cancel());
        m.step(len);
        assert_eq!(
            (m.state, m.anims[10].t, m.text()),
            (MainState::Opening, 0.0, None)
        );
        assert!(!m.anims[11].shown() && !m.anims[0].shown());
        // the open table's longest row is the sub-cursor's 0-11
        for _ in 0..11 {
            m.step(len);
        }
        assert_eq!(m.state, MainState::Subs);
        assert_eq!((m.anims[10].t, m.text()), (120.0, Some(37)));
        assert_eq!(m.bar(1), Some((10, 120.0, Some(53))));
        m.move_cursor(true);
        m.step(len);
        assert_eq!((m.sub, m.anims[10].t), (1, 121.0));
        // ✕ closes the column: back at the items on シングルモード
        m.cancel();
        m.step(len);
        assert_eq!(
            (m.state, m.anims[10].t, m.text()),
            (MainState::Closing, 210.0, Some(38))
        );
        for _ in 0..10 {
            m.step(len);
        }
        assert_eq!((m.state, m.cursor), (MainState::Items, 0));
        assert!(m.confirm());
        for _ in 0..12 {
            m.step(len);
        }
        m.move_cursor(true);
        assert!(m.confirm());
        // the chosen table's frames 110-119, then the update that sets the page's flag
        for _ in 0..10 {
            m.step(len);
        }
        assert_eq!((m.anims[10].t, m.result, m.text()), (119.0, None, Some(38)));
        m.step(len);
        assert_eq!(m.result, Some(MainResult::Single(1)));
        assert_eq!(m.tones, [0, 0, 0, 0, 1, 0, 2, 1, 0, 4]);
        // the greeting, シングルモード twice, フリー対戦モード
        assert_eq!(m.voices, [3, 0xC, 0xC, 0x12]);
    }

    #[test]
    fn bar_layout_right_to_left() {
        // △ 暦語録選択, ○ 決定, ✕ 戻る: icons 16 wide, labels 70 / 28 / 28
        let l = bar_layout(476.0, &[16.0; 3], &[70.0, 28.0, 28.0]);
        assert_eq!(l, [(300.0, 372.0), (394.0, 424.0), (446.0, 476.0)]);
    }

    #[test]
    fn story_flow() {
        let intro: Vec<_> = (0..19).map(|i| (i, 4, 0.0, 11.0)).collect();
        let idle: Vec<_> = (0..19)
            .map(|i| match i {
                0 => (0, 3, 20.0, 80.0),
                1..=6 => (i, 2, -1.0, -1.0),
                _ => (i, 2, 20.0, -1.0),
            })
            .collect();
        let leave: Vec<_> = (0..19).map(|i| (i, 4, 110.0, 119.0)).collect();
        let d = eboot(&[
            (STORY_INTRO, &intro),
            (STORY_IDLE, &idle),
            (STORY_LEAVE, &leave),
        ]);
        let len = |_, _| 300.0;
        let mut m = StoryMenu::new(
            &d,
            [6, 1, 7, 19],
            0,
            Progress {
                open: [true; STORIES],
                new: [false; STORIES],
                ..Progress::default()
            },
        );
        // the "new" marks and rank stamps stay hidden (none new, no ranks); the intro takes 11 frames, and the
        // titles' hold starts on the next
        assert!(m.anims[3][1].shown() && !m.anims[3][7].shown() && !m.anims[3][13].shown());
        for _ in 0..11 {
            m.step(len);
        }
        assert_eq!(m.state, StoryState::Items);
        m.step(len);
        assert_eq!((m.anims[3][1].t, m.anims[3][2].t), (120.0, 20.0));
        assert_eq!(
            (m.anims[2][1].play, m.text()),
            (Play::Once(Some((0.0, 11.0))), 260)
        );
        // → from the tutorial wraps to つばさキャット: its animal and skyline come in, the tutorial's go out
        m.move_cursor(false);
        m.step(len);
        assert_eq!((m.cursor, m.anims[3][6].t, m.bar().2), (5, 120.0, 20));
        assert_eq!(m.anims[0][5].play, Play::Once(Some((0.0, 10.0))));
        assert_eq!(m.anims[2][1].play, Play::Once(Some((110.0, 115.0))));
        m.move_cursor(true);
        m.move_cursor(true);
        // ○ asks (the dialog); はい leaves
        assert!(m.confirm());
        assert_eq!(m.state, StoryState::Items);
        m.play();
        // input is not taken while leaving
        m.cancel();
        assert!(!m.confirm());
        m.step(len);
        assert_eq!((m.state, m.anims[3][1].t), (StoryState::Leaving, 110.0));
        for _ in 0..9 {
            m.step(len);
        }
        assert_eq!(m.result, Some(StoryResult::Story(1)));
        assert_eq!(m.tones, [0, 0, 0, 1]);
        assert_eq!(m.voices, [0x67]);
    }

    #[test]
    fn dialog_flow() {
        // the game's rows, shortened: the box and icon 0-10 once, the cursor bar too, a text anchor unseen
        let row = |a: i32, m: i32, f: f32, t: f32| {
            [
                a.to_le_bytes(),
                m.to_le_bytes(),
                f.to_le_bytes(),
                t.to_le_bytes(),
                [0; 4],
            ]
            .concat()
        };
        let mut d = vec![0u8; 0x17A000];
        for (addr, from, to) in [(DIALOG_OPEN.0, 0.0, 10.0), (DIALOG_CLOSE.0, 110.0, 119.0)] {
            let rows: Vec<u8> = [(0, 4), (1, 0), (5, 4), (8, 5)]
                .iter()
                .flat_map(|&(a, m)| {
                    row(
                        a,
                        if addr == DIALOG_CLOSE.0 && m == 0 {
                            4
                        } else {
                            m
                        },
                        from,
                        to,
                    )
                })
                .collect();
            d[addr + 0xC0..addr + 0xC0 + rows.len()].copy_from_slice(&rows);
        }
        let len = |_| 300.0;
        // nothing shows while the texts are made; then the open table starts with tone 3
        let mut b = Dialog::new(&d, 4, 3, true);
        assert!(!b.shown() && !b.anims[1].shown());
        b.step(len);
        b.step(len);
        assert!(!b.shown() && b.tones.is_empty());
        // no key acts before it shows
        b.move_cursor(true);
        b.confirm();
        b.cancel();
        assert!(b.chosen.is_none() && b.cursor == 1 && b.tones.is_empty());
        b.step(len);
        assert_eq!(
            (b.state, b.tones.as_slice()),
            (DialogState::Opening, &[3][..])
        );
        // the quit dialog's 44 characters: 15 updates after the press's (test 93)
        let quit = [
            "タイトルに戻ります。\nよろしいですか？\n（セーブされていないデータは失われます。）",
            "はい",
            "いいえ",
        ];
        assert_eq!(dialog_shows(&quit.map(String::from)), 16);
        let mut b = Dialog::new(&d, 4, 0, true);
        // the "!" icon plays though its row says mode 0; the text anchor plays unseen
        assert!(b.anims[1].shown() && !b.anims[8].shown());
        assert_eq!((b.cursor, b.bar()), (1, (10, 15)));
        b.move_cursor(true);
        assert_eq!(b.cursor, 1);
        for _ in 0..10 {
            b.step(len);
        }
        assert_eq!(
            (b.state, b.voices.as_slice()),
            (DialogState::Choosing, &[0x3A][..])
        );
        // ↓ wraps to はい; ○ answers yes after the close table's 9 frames
        b.move_cursor(true);
        b.confirm();
        b.cancel();
        // the close table's first frame shows on the key's update
        b.step(len);
        assert_eq!((b.state, b.anims[0].t), (DialogState::Closing, 110.0));
        for _ in 0..8 {
            b.step(len);
        }
        assert!(b.answer.is_none() && b.shown());
        b.step(len);
        assert!(!b.shown());
        assert_eq!((b.answer, b.tones.as_slice()), (Some(true), &[3, 0, 4][..]));
        // いいえ is a no, with tone 2
        let mut b = Dialog::new(&d, 4, 0, true);
        for _ in 0..10 {
            b.step(len);
        }
        b.confirm();
        for _ in 0..10 {
            b.step(len);
        }
        assert_eq!((b.answer, b.tones.as_slice()), (Some(false), &[3, 2][..]));
        // the list: from row 0, ↑ wraps to row 3, ○ answers the row with tone 1
        let mut b = Dialog::list(&d, 0);
        assert_eq!((b.cursor, b.bar(), b.anims[1].shown()), (0, (19, 24), true));
        for _ in 0..10 {
            b.step(len);
        }
        b.move_cursor(false);
        assert_eq!((b.cursor, b.state), (3, DialogState::Choosing));
        b.confirm();
        for _ in 0..10 {
            b.step(len);
        }
        assert_eq!(
            (b.answer, b.bar(), b.tones.as_slice()),
            (Some(true), (22, 27), &[3, 0, 1][..])
        );
        // and ✕ cancels it, with tone 2 (the list after a battle then decides by the row)
        let mut b = Dialog::list(&d, 0);
        for _ in 0..10 {
            b.step(len);
        }
        b.cancel();
        for _ in 0..10 {
            b.step(len);
        }
        assert_eq!((b.answer, b.tones.as_slice()), (Some(false), &[3, 2][..]));
    }

    #[test]
    fn title_flow() {
        let len = |i: usize| [100.0, 80.0, 20.0, 210.0, 120.0][i];
        let mut t = Title::new(false);
        // START is not taken while "press START button" fades in (frames 0-35)
        t.start();
        assert!(t.tones.is_empty());
        for _ in 0..35 {
            t.step(len);
        }
        assert_eq!(t.state, TitleState::PressStart);
        assert_eq!(t.anims[1].play, Play::Loop(35.0, 80.0));
        // the blinking loops back to 35 after 80
        for _ in 0..46 {
            t.step(len);
        }
        assert_eq!(t.anims[1].t, 35.0);
        t.start();
        assert_eq!((t.state, t.tones.as_slice()), (TitleState::Flash, &[7][..]));
        // the flash plays its 20 frames and is done on the next, then the choices take 15
        for _ in 0..21 {
            t.step(len);
        }
        assert_eq!(t.state, TitleState::MenuIn);
        assert!(!t.anims[2].shown());
        for _ in 0..15 {
            t.step(len);
        }
        assert_eq!(t.state, TitleState::Menu);
        // ↑ from はじめから wraps to データインストール; ↓ goes back
        t.move_cursor(false);
        t.step(len);
        assert_eq!((t.cursor, t.anims[4].t, t.bar_node()), (2, 112.0, 9));
        t.move_cursor(true);
        t.confirm();
        assert_eq!(t.tones, [7, 0, 0, 7]);
        for _ in 0..9 {
            t.step(len);
        }
        assert_eq!(t.chosen, None);
        t.step(len);
        assert_eq!(t.chosen, Some(0));
        // the title call plays as the opening ends; no logo page once a choice is made
        assert_eq!(t.voices, [2]);
        for _ in 0..TITLE_IDLE {
            t.step(len);
        }
        assert!(!t.idle());
        // with a save the cursor starts on つづきから
        assert_eq!(Title::new(true).cursor, 1);
    }

    #[test]
    fn title_idles_to_the_logo() {
        let len = |i: usize| [100.0, 80.0, 20.0, 210.0, 120.0][i];
        let mut t = Title::new(false);
        for _ in 1..TITLE_IDLE {
            t.step(len);
        }
        assert!(!t.idle());
        t.step(len);
        assert!(t.idle());
        // the four logos in turn, each in from white and out to it, the navigator reading the first two out
        let mut l = Logo::new();
        l.press();
        assert_eq!((l.at, l.level()), (0, 1.0));
        let mut n = 0;
        while !l.closed {
            l.step(false);
            n += 1;
        }
        assert_eq!(
            (l.at, l.level(), l.voices.as_slice()),
            (3, 1.0, &[0, 1][..])
        );
        // the fades, the 2 s and the change of logo; a longer voice adds to it (12.9 s in all in test 93)
        assert_eq!(n, 2 * (15 + 60 + 15 + 1) + 2 * (15 + 61 + 15 + 1));
        // a voice still playing keeps its logo up; a key shows the next one at once
        let mut l = Logo::new();
        for _ in 0..200 {
            l.step(true);
        }
        assert_eq!((l.at, l.level()), (0, 0.0));
        l.press();
        assert_eq!((l.at, l.level()), (1, 0.0));
    }

    #[test]
    fn voices() {
        // the greeting is one of entries 3-6, on every 100th visit entry 8; an item's id plays that entry
        assert_eq!((voice_entries(3, 1), voice_entries(3, 100)), (3..7, 8..9));
        assert_eq!(
            (voice_entries(0x3D, 1), voice_entries(0x66, 1)),
            (0x3D..0x3F, 0x66..0x67)
        );
        let mut rng = crate::battle::Rng(4);
        for last in 0..12 {
            let n = navigator(&mut rng, last);
            assert!(n < 12 && n != 9 && n != last);
        }
    }
}
