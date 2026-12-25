// SPDX-License-Identifier: MPL-2.0
//! The result pages after a story match (the battle's phase 7, state table 0x1923D0): the match's own (page 0xF,
//! `FUN_000a2bac`), a won story's total (page 0x10, `FUN_000a3728`) and what comes next (page 0x12,
//! `FUN_000a1f20`). Read from the code.
//! shortcut: the tutorial's page 24 and the notices for new items and the save are not here

use crate::menu::{Anim, Play};

/// The numbers a match leaves (`FUN_000463d4`): its (chapter, battle), whether side 0 won, the updates side 0 took
/// to choose (setup +0x174), the award bits (setup +0x184) and the rank (`rank`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Score {
    pub at: (usize, usize),
    pub won: bool,
    pub time: u32,
    pub awards: u32,
    pub rank: usize,
}

/// The award bits a round adds for its winner (`FUN_0002f24c`): bit 2 for a win by a finished special, bits 6–19 for
/// the round's longest combo of 2 to 15 lines.
/// shortcut: the other bits (a cut-in, the janken, a counter, the reversal, パーフェクト) are for things side 0 can't
/// do in the engine
pub fn awards(combo: usize, special: bool) -> u32 {
    let hits = if (2..=15).contains(&combo) {
        1 << (combo + 4)
    } else {
        0
    };
    hits | (special as u32) << 2
}

/// The match's rank (`FUN_0002f3f8`): 5 in the tutorial, 1 for a loss, else 2 (可) to 5 (秀) by points for the time
/// and the awards.
pub fn rank(won: bool, tutorial: bool, time: u32, awards: u32) -> usize {
    if tutorial || !won {
        return if tutorial { 5 } else { 1 };
    }
    let mut points = if time < 900 {
        1000 - time / 150 * 100
    } else {
        0
    };
    for (bit, n) in [50, 50, 300, 400, 1000, 500].into_iter().enumerate() {
        points += (awards >> bit & 1) * n;
    }
    // only the longest combo counts
    if let Some(top) = (6..20).rev().find(|b| awards >> b & 1 != 0) {
        points += (100 + 50 * (top - 6)).min(500);
    }
    match points {
        1300.. => 5,
        700.. => 4,
        300.. => 3,
        _ => 2,
    }
}

/// The doughnuts a match gives (`FUN_000a3320`).
pub fn doughnuts(s: &Score) -> u32 {
    if s.won {
        [0, 0, 2, 3, 5, 10][s.rank]
    } else {
        0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// page 0xF
    Match,
    /// page 0x10, with the story's rank and its four battles'
    Story(usize, [usize; 4]),
    /// page 0x12
    Next,
}

/// The files with the background, the texts and stamps, the doughnuts, and page 0x12's cards.
const BACK: u32 = 14137;
const STAMPS: u32 = 14141;
pub const DOUGHNUTS: u32 = 14139;
const CARDS: u32 = 14083;
/// Each chapter's animal and name colours (tables 0x1560C8 and 0x156154); the tutorial's is not shown.
const CHAPTERS: [u32; 6] = [14053, 14039, 14047, 14041, 14049, 14053];
/// The verdict per rank 2–5 and for a loss: the stamp, the navigator's voice and the `es_s_btl` tone
/// (`FUN_000a47f0`).
const VERDICTS: [(usize, usize, i32); 5] = [
    (0x43, 0x43, 0x26),
    (0x44, 0x42, 0x27),
    (0x45, 0x41, 0x28),
    (0x46, 0x40, 0x2A),
    (0x47, 0x44, 0x29),
];
/// A step's wait: the timer's 30 and the update it runs out on.
const WAIT: u32 = 31;

pub struct Page {
    pub kind: Kind,
    pub score: Score,
    /// the page's sprite files and their anims, in drawing order
    pub files: Vec<u32>,
    pub anims: Vec<Vec<Anim>>,
    /// the page's step (+0x80) and the updates left in its wait
    state: usize,
    wait: u32,
    /// the time counting up, in seconds, and the ones digit it last showed
    clock: f32,
    ones: i32,
    /// what to play: `es_s_btl` tones, `es_s_sys` tones, navigator voices and voice list entries (category 0)
    pub tones: Vec<i32>,
    pub sys: Vec<i32>,
    pub voices: Vec<usize>,
    pub streams: Vec<usize>,
    /// the match's doughnuts are due: they are counted as their anim starts
    pub paid: bool,
    /// ○ has ended the page: it closes with the next update
    leaving: bool,
    pub closed: bool,
}

/// Played once from 0 to `to` and held (mode 4).
fn once(to: f32) -> Play {
    Play::Once(Some((0.0, to)))
}

impl Page {
    /// `counts` gives a file's number of anims.
    pub fn new(kind: Kind, score: Score, counts: impl Fn(u32) -> usize) -> Page {
        let (c, b) = score.at;
        let files = match kind {
            Kind::Match => vec![BACK, CHAPTERS[c], STAMPS, DOUGHNUTS],
            Kind::Story(..) => vec![BACK, CHAPTERS[c], STAMPS],
            Kind::Next => vec![CARDS],
        };
        let mut p = Page {
            kind,
            score,
            anims: files
                .iter()
                .map(|&f| vec![Anim::default(); counts(f)])
                .collect(),
            files,
            state: 0,
            wait: if kind == Kind::Next { 91 } else { WAIT },
            clock: 0.0,
            ones: 0,
            tones: vec![],
            sys: vec![],
            voices: vec![],
            streams: vec![],
            paid: false,
            leaving: false,
            closed: false,
        };
        // the set-ups (`FUN_000a429c`, `FUN_000a52e4`, `FUN_000a2088`): mode 2, held on frame 0
        if kind == Kind::Next {
            p.play(0, &[0], Play::Keep);
            return p;
        }
        p.play(0, &[0, 1], Play::Keep);
        if c > 0 {
            p.play(1, &[0], Play::Keep);
        }
        p.play(2, &[0, 0x2C + c], Play::Keep);
        if kind == Kind::Match {
            p.play(0, &[2], Play::Keep);
            p.play(2, &[0x38, 0x3B, 0x3C, 0x3D, 0x3E], Play::Keep);
            // 0x1560F0: the battle's letter A–D in the chapter's colour
            if c > 0 {
                p.play(2, &[24 + (c - 1) * 4 + b], Play::Keep);
            }
            p.play(3, &[0], Play::Keep);
        } else {
            p.play(0, &[3], once(15.0));
            p.play(2, &[0x39], Play::Keep);
        }
        p
    }

    fn play(&mut self, file: usize, anims: &[usize], play: Play) {
        for &a in anims {
            self.anims[file][a].set(play);
        }
    }

    /// The wait is over; it starts again for the next step.
    fn waited(&mut self) -> bool {
        self.wait = self.wait.saturating_sub(1);
        let over = self.wait == 0;
        if over {
            self.wait = WAIT;
        }
        over
    }

    /// The awards' texts (`FUN_000a3558`): each one's group 1 text and the ID14141 anim and node it hangs on.
    pub fn awards(&self) -> impl Iterator<Item = (usize, usize, u32)> + use<> {
        // `FUN_000a2f7c` keeps the highest of bits 6–19
        let bits = self.score.awards;
        let top = (6..20).rev().find(|b| bits >> b & 1 != 0);
        let shown = (0..20).filter(move |&b| bits >> b & 1 != 0 && (b < 6 || Some(b) == top));
        shown
            .enumerate()
            .map(|(k, bit)| (270 + bit, 0x4A + k, 86 + k as u32))
    }

    /// Whether the button bar (○ 決定) shows: page 0xF's from the start, page 0x10's once its stamps are done.
    pub fn bar(&self) -> bool {
        match self.kind {
            Kind::Match => true,
            Kind::Story(..) => self.state == 3,
            Kind::Next => false,
        }
    }

    /// One update; `len` is an anim's length, by the file's place in `files`.
    pub fn step(&mut self, len: impl Fn(usize, usize) -> f32) {
        for a in self.anims.iter_mut().flatten() {
            a.step();
        }
        // `FUN_00093a8c`: every anim of a file played once is done
        let done = |p: &Page, w: usize| {
            p.anims[w]
                .iter()
                .enumerate()
                .all(|(i, a)| a.done(len(w, i)))
        };
        match (self.kind, self.state) {
            _ if self.leaving => self.closed = true,
            // the awards slide in one after another, each with tone 0x23 as it arrives
            (Kind::Match, 0) if self.waited() => {
                for (k, (_, anim, _)) in self.awards().enumerate() {
                    self.play(2, &[anim], Play::Unseen(Some((0.0, 15.0 * k as f32 + 5.0))));
                }
                self.state = 1;
            }
            (Kind::Match, 1) if !done(self, 2) => {
                let in_place = |(k, (_, anim, _)): (usize, (usize, usize, u32))| {
                    self.anims[2][anim].t == 15.0 * k as f32 + 4.0
                };
                let n = self.awards().enumerate().filter(|&a| in_place(a)).count();
                self.tones.extend(std::iter::repeat_n(0x23, n));
            }
            (Kind::Match, 1) if self.waited() => self.state = 2,
            (Kind::Match, 2) if !done(self, 2) => {}
            (Kind::Match, 2) if self.clock < self.time() => self.count_up(),
            (Kind::Match, 2) if self.waited() => {
                let rank = self.score.won.then_some(self.score.rank);
                self.play(2, &[0x48, 0x49], once(20.0));
                let voice = self.verdict(rank);
                self.voices.push(voice);
                self.state = 3;
            }
            (Kind::Match, 3) if done(self, 2) => {
                let rank = if self.score.won { self.score.rank } else { 1 };
                self.play(3, &[rank], once(75.0));
                self.paid = true;
                self.state = 4;
            }
            (Kind::Match, 4) if done(self, 3) => self.state = 5,
            // the four battles' stamps (0xA3B80), then the story's own (`FUN_000a5580`) with B_KYM_370
            (Kind::Story(_, ranks), 0) if self.waited() => {
                self.play(2, &[1, self.score.at.0 + 1, 7], once(15.0));
                for (b, r) in ranks.into_iter().enumerate() {
                    self.play(2, &[8 + 4 * b + r.saturating_sub(2)], once(15.0));
                }
                self.state = 1;
            }
            (Kind::Story(rank, _), 1) if done(self, 2) && self.waited() => {
                self.play(2, &[0x39, 0x48, 0x49], once(20.0));
                self.verdict(Some(rank));
                self.streams.push(0x173);
                self.state = 2;
            }
            (Kind::Story(..), 2) if done(self, 2) => self.state = 3,
            // B_KRN_016, B_TUK_009, then the next story's name read out
            (Kind::Next, 0) if self.waited() => self.card(1, &[1], 0xC69),
            (Kind::Next, 1) if self.waited() => {
                let c = self.score.at.0;
                self.card(2, &[3 + c, 12], 3999 + c);
            }
            (Kind::Next, 2) if self.waited() => self.closed = true,
            _ => {}
        }
    }

    /// The choice time in seconds (setup +0x174 / 30, at most 5999).
    fn time(&self) -> f32 {
        (self.score.time as f32 / 30.0).min(5999.0)
    }

    /// `FUN_000a47f0`: the time counts up in 30 updates, m:ss, with tone 0x24 at each change of the last digit; a 0
    /// for the tens of minutes stays hidden.
    fn count_up(&mut self) {
        let time = self.time();
        self.clock = (self.clock + time / 30.0).min(time);
        let t = self.clock as i32;
        let digit = |n: i32| Play::Hold(Some(n as f32));
        let tens = if t < 600 {
            Play::Hidden
        } else {
            digit(t / 600)
        };
        self.play(2, &[0x3A], tens);
        self.play(2, &[0x3B], digit(t % 600 / 60));
        self.play(2, &[0x3D], digit(t % 60 / 10));
        self.play(2, &[0x3E], digit(t % 10));
        if t % 10 != self.ones {
            self.ones = t % 10;
            self.tones.push(0x24);
        }
    }

    /// The verdict's stamp, tone and, for ranks 4 and 5, its two looping glows; returns the navigator's voice.
    fn verdict(&mut self, rank: Option<usize>) -> usize {
        let (stamp, voice, tone) = VERDICTS[rank.map_or(4, |r| r.clamp(2, 5) - 2)];
        self.play(2, &[stamp], once(20.0));
        if let Some(r @ 4..) = rank {
            // mode 3 without bounds: the anim's own loop
            self.play(
                2,
                &[0x3F + 2 * (r - 4), 0x40 + 2 * (r - 4)],
                Play::Hold(None),
            );
        }
        self.tones.push(tone);
        voice
    }

    /// Page 0x12's next step: its cards in place of the last ones, for 91 updates, and a voice.
    fn card(&mut self, state: usize, anims: &[usize], voice: usize) {
        self.anims[0].fill(Anim::default());
        self.play(0, anims, Play::Hold(None));
        self.streams.push(voice);
        (self.state, self.wait) = (state, 91);
    }

    /// ○ (`FUN_000a3038`): ends the page once it is done, else cuts a wait short; the verdict plays out.
    pub fn press(&mut self) {
        match (self.kind, self.state) {
            _ if self.leaving => {}
            (Kind::Match, 5) | (Kind::Story(..), 3) => {
                self.sys.push(1);
                self.leaving = true;
            }
            (Kind::Match, 0..=2) | (Kind::Story(..), 0 | 1) => self.wait = 1,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks() {
        // test 93: 可 after 1:01 with no awards
        assert_eq!(rank(true, false, 1830, 0), 2);
        assert_eq!(
            [0, 149, 150, 749, 750, 899, 900].map(|t| rank(true, false, t, 0)),
            [4, 4, 4, 3, 3, 3, 2]
        );
        assert_eq!((rank(false, false, 0, 0), rank(false, true, 0, 0)), (1, 5));
        // a special and a combo of 2 on a quick win
        assert_eq!(awards(2, true), 0b100_0100);
        assert_eq!(
            (awards(1, false), awards(15, false), awards(16, false)),
            (0, 1 << 19, 0)
        );
        assert_eq!(rank(true, false, 0, awards(2, true)), 5);
        // a combo of 2 gives 100, of 10 or more 500; only the longest counts
        assert_eq!(rank(true, false, 900, awards(5, false)), 2);
        assert_eq!(rank(true, false, 900, awards(6, false)), 3);
        assert_eq!(
            rank(true, false, 900, awards(15, false) | awards(6, false)),
            3
        );
    }

    fn run(p: &mut Page, updates: usize) {
        for _ in 0..updates {
            p.step(|_, _| 0.0);
        }
    }

    /// Page 0xF: 31 updates, the awards, 31 more, 30 of counting, 31 more, the stamp's 20 and the doughnuts' 75.
    #[test]
    fn match_page() {
        let score = Score {
            at: (1, 0),
            won: true,
            time: 1830,
            awards: 1 << 2 | 1 << 6 | 1 << 8,
            rank: 2,
        };
        let mut p = Page::new(Kind::Match, score, |_| 85);
        assert_eq!(
            p.awards().collect::<Vec<_>>(),
            [(272, 0x4A, 86), (278, 0x4B, 87)]
        );
        run(&mut p, 31);
        assert_eq!((p.state, p.tones.len()), (1, 0));
        run(&mut p, 19);
        assert_eq!(p.tones, [0x23, 0x23]);
        run(&mut p, 1 + 30);
        assert_eq!(p.state, 2);
        run(&mut p, 31);
        // 1:01
        assert_eq!([0x3B, 0x3D, 0x3E].map(|a| p.anims[2][a].t), [1.0, 0.0, 1.0]);
        assert!(!p.anims[2][0x3A].shown());
        p.press();
        run(&mut p, 1);
        assert_eq!(
            (p.state, p.voices.as_slice(), p.tones.last()),
            (3, &[0x43][..], Some(&0x26))
        );
        // no key ends the verdict
        p.press();
        run(&mut p, 20);
        assert!(p.paid && !p.closed);
        run(&mut p, 75);
        p.press();
        // a second ○ is not heard
        p.press();
        assert_eq!(p.sys, [1]);
        run(&mut p, 1);
        assert!(p.closed);
        assert_eq!(
            (
                doughnuts(&score),
                doughnuts(&Score {
                    won: false,
                    ..score
                })
            ),
            (2, 0)
        );
    }

    #[test]
    fn story_and_next_pages() {
        let score = Score {
            at: (1, 3),
            won: true,
            ..Default::default()
        };
        let mut p = Page::new(Kind::Story(3, [2, 4, 4, 4]), score, |_| 85);
        run(&mut p, 31);
        // test 93: 可 優 優 優
        assert!([8, 14, 18, 22].iter().all(|&a| p.anims[2][a].shown()));
        run(&mut p, 15 + 30);
        assert_eq!(
            (p.anims[2][0x44].shown(), p.streams.as_slice()),
            (true, &[0x173][..])
        );
        assert!(!p.bar());
        run(&mut p, 20);
        p.press();
        run(&mut p, 1);
        assert!(p.bar() && p.closed);
        let mut p = Page::new(Kind::Next, score, |_| 13);
        run(&mut p, 182);
        assert_eq!(p.streams, [0xC69, 4000]);
        assert!(p.anims[0][4].shown() && p.anims[0][12].shown() && !p.anims[0][1].shown());
        run(&mut p, 91);
        assert!(p.closed);
    }
}
