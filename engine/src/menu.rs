//! The game's menu pages. The menu manager (`FUN_00094bb8`) opens numbered pages (`FUN_00097c50`); a page plays
//! animations of its sprite files with `FUN_00093750` and steps them once a frame with `FUN_000934b0`. So far the
//! title page (page 1, `FUN_000a720c`, sprite file ID14157), opened by the title sequence (sequence 3,
//! `FUN_0001ebec`), and the main menu page (page 2, `FUN_00098fd8`).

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
            Play::Hold(Some(f)) | Play::Loop(f, _) | Play::Once(Some((f, _))) => f,
            Play::Keep => self.t,
            _ => 0.0,
        };
    }

    /// One frame (`FUN_000934b0`).
    fn step(&mut self) {
        match self.play {
            Play::Hidden | Play::Hold(Some(_)) | Play::Keep => {}
            Play::Hold(None) | Play::Once(None) => self.t += 1.0,
            Play::Loop(from, to) => {
                self.t = if self.t + 1.0 > to {
                    from
                } else {
                    self.t + 1.0
                }
            }
            Play::Once(Some((_, to))) => self.t = (self.t + 1.0).min(to),
        }
    }

    /// `FUN_00093b08`: a played-once animation is done at its to frame (or its length); the others count as done.
    fn done(&self, len: f32) -> bool {
        match self.play {
            Play::Once(Some((_, to))) => self.t >= to,
            Play::Once(None) => self.t >= len,
            _ => true,
        }
    }

    pub fn shown(&self) -> bool {
        self.play != Play::Hidden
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
}

/// The title's choices (anim 4's three rows).
const CHOICES: usize = 3;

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
        }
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
        let done = self.anims.iter().enumerate().all(|(i, a)| a.done(len(i)));
        match self.state {
            TitleState::Opening if done => self.set(TitleState::PressStart),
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

/// A page's animation table (`FUN_0009fa94`): `n` 16-byte rows {s32 anim, s32 mode, f32 from, f32 to} at `addr`
/// in the EBOOT (file offset = address + 0xC0). Each row as `FUN_00093750` plays it.
pub fn table(eboot: &[u8], addr: usize, n: usize) -> Vec<(usize, Play)> {
    let at = |o: usize| eboot[o..o + 4].try_into().unwrap();
    (0..n)
        .map(|k| addr + 0xC0 + 16 * k)
        .map(|o| {
            let (anim, mode) = (i32::from_le_bytes(at(o)), i32::from_le_bytes(at(o + 4)));
            let (from, to) = (
                f32::from_le_bytes(at(o + 8)),
                f32::from_le_bytes(at(o + 12)),
            );
            let range = from >= 0.0 && to >= 0.0;
            let play = match mode {
                2 if from >= 0.0 => Play::Hold(Some(from)),
                2 => Play::Keep,
                3 if range => Play::Loop(from, to),
                3 => Play::Hold(None),
                // shortcut: mode 5 (4 but hidden, FUN_00093750) is drawn, until a table read uses it
                4 | 5 if range => Play::Once(Some((from, to))),
                4 | 5 => Play::Once(None),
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
    /// the item (0 シングルモード … 7 しのびューアー)
    pub cursor: usize,
    /// シングルモード's sub-item
    pub sub: usize,
    pub result: Option<MainResult>,
    /// `es_s_sys` tones to play
    pub tones: Vec<i32>,
    tables: [Vec<(usize, Play)>; 7],
    leaving: Option<MainResult>,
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
            tables,
            leaving: None,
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
                self.apply(1);
                self.state = MainState::Items;
            }
            MainState::Opening if done => {
                self.apply(4);
                self.state = MainState::Subs;
            }
            MainState::Leaving if done => self.result = self.leaving,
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
    }

    /// ← / → (`FUN_0009a658`, `FUN_0009a790`, `FUN_0009a6bc`, `FUN_0009a7f4`): ← adds one (the items run right to
    /// left), → takes one; both wrap, with tone 0.
    pub fn move_cursor(&mut self, left: bool) {
        let (c, n) = match self.state {
            MainState::Items => (&mut self.cursor, ITEMS),
            MainState::Subs => (&mut self.sub, SINGLE_SUBS),
            _ => return,
        };
        *c = (*c + if left { 1 } else { n - 1 }) % n;
        self.tones.push(0);
    }

    /// ○ (`FUN_0009d604`, `FUN_0009dac4`): シングルモード opens (tone 1); a sub-item is chosen (tone 4). False for
    /// an item whose screen the engine does not have.
    pub fn confirm(&mut self) -> bool {
        match self.state {
            MainState::Items if self.cursor == 0 => {
                self.apply(3);
                self.sub = 0;
                self.state = MainState::Opening;
                self.tones.push(1);
            }
            MainState::Subs => {
                self.apply(5);
                self.leaving = Some(MainResult::Single(self.sub));
                self.state = MainState::Leaving;
                self.tones.push(4);
            }
            _ => return false,
        }
        true
    }

    /// ✕: at the items, back to the title (tone 2; the game asks first, タイトルに戻ります…, `FUN_0009a8c8`); in
    /// シングルモード, its column closes (`FUN_0009e744`, tone 2).
    /// shortcut: the yes/no dialog is not drawn, ✕ goes back at once; until the dialog box is decoded
    pub fn cancel(&mut self) {
        match self.state {
            MainState::Items => {
                self.apply(2);
                self.leaving = Some(MainResult::Back);
                self.state = MainState::Leaving;
            }
            MainState::Subs => {
                self.apply(6);
                self.state = MainState::Closing;
            }
            _ => return,
        }
        self.tones.push(2);
    }

    /// The description shown (system text group 1), while an item or sub-item is chosen.
    pub fn text(&self) -> Option<usize> {
        match self.state {
            MainState::Items => Some(ITEM_TEXT[self.cursor]),
            MainState::Subs => Some(SINGLE_TEXT[self.sub]),
            _ => None,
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

#[cfg(test)]
mod tests {
    use super::*;

    /// An EBOOT holding the main menu's tables: each row {anim, mode, from, to}.
    fn eboot(tables: &[((usize, usize), &[(i32, i32, f32, f32)])]) -> Vec<u8> {
        let mut d = vec![0u8; 0x155000];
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
            m.step(len);
        }
        assert_eq!(m.state, MainState::Items);
        assert_eq!(
            (m.anims[0].play, m.anims[2].t, m.anims[3].t),
            (Play::Loop(20.0, 80.0), 120.0, 20.0)
        );
        assert_eq!(m.text(), Some(27));
        // → from シングルモード wraps to しのびューアー; ← comes back; 通信対戦 is refused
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
        assert_eq!(m.state, MainState::Opening);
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
        for _ in 0..10 {
            m.step(len);
        }
        assert_eq!((m.state, m.cursor), (MainState::Items, 0));
        assert!(m.confirm());
        for _ in 0..11 {
            m.step(len);
        }
        m.move_cursor(true);
        assert!(m.confirm());
        for _ in 0..9 {
            m.step(len);
        }
        assert_eq!(m.result, Some(MainResult::Single(1)));
        assert_eq!(m.tones, [0, 0, 0, 0, 1, 0, 2, 1, 0, 4]);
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
        // the flash plays its 20 frames, then the choices take 15
        for _ in 0..20 {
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
        // with a save the cursor starts on つづきから
        assert_eq!(Title::new(true).cursor, 1);
    }
}
