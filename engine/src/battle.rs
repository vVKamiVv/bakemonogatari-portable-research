// SPDX-License-Identifier: MPL-2.0
//! Battle rules (docs/battle-flow.md#the-rules): type matchups, the bar, the gauges and winning.
//! Pure state, no I/O. The tutorial's ±999 stop is not modelled.

use crate::formats::{TalkLine, i32_at};

/// The bar's ends (battle +0x44): plus is side 0's win, minus side 1's.
pub const END: i32 = 1000;
/// A full gauge (player +0x10).
pub const FULL: i32 = 1000;

/// FUN_0004d718: the attacker's line type against the defender's last one. 0 beats 1, 1 beats 2, 2 beats 0:
/// a win is 1.2, a loss 0.8, a draw (the same type, or the defender's is 3) 1.0. Nothing played yet is a win.
pub fn factor(mine: i16, theirs: Option<i16>) -> f32 {
    match theirs {
        None => 1.2,
        Some(t) if t == 3 || t == mine => 1.0,
        Some(t) if matches!((mine, t), (0, 1) | (1, 2) | (2, 0)) => 1.2,
        Some(_) => 0.8,
    }
}

#[derive(Default)]
pub struct Battle {
    /// battle character of each side (picks the line's against% column)
    pub chr: [usize; 2],
    pub bar: i32,
    pub gauge: [i32; 2],
    /// type of each side's last line (player +0x324)
    pub last: [Option<i16>; 2],
    /// the last card's or combo line's push, before the bar's ends
    pub push: i32,
    /// player +0x28: the side has started a special or countered (FUN_0003cdc0, FUN_0003ceac; not in the tutorial);
    /// FUN_0003d564 then refuses another. It lasts the whole battle: the players are made once (FUN_00034854) and
    /// the round set-up clears it only before the first round (FUN_0003c048 -> FUN_0003c18c); the caller carries it
    /// into each round's Battle
    pub used: [bool; 2],
    /// player +0x52C / +0x4B4 (count +0x4B0): the round's plays, newest first, at most 30 (FUN_0003c98c, FUN_0003ca84,
    /// FUN_0003cc30 add a line as its scene starts), each with deck entry +0x14: the play ran to its scene's end
    /// (FUN_0003cf94; a cut card never does)
    pub history: [Vec<(u16, bool)>; 2],
    /// player +0x328: the opponent's last line (FUN_0003d6b8 as each line plays)
    pub seen: [Option<u16>; 2],
    /// each side's bonus rule table (rules 1–3): its line file's ID − 2, rows of 10 (character code, card + 1)
    pub tables: [Vec<[[i16; 2]; 10]>; 2],
}

/// The game's character codes (the talk database's order + 1) by battle character: FUN_0004cc5c, FUN_00040e14.
const CODE: [i16; 12] = [1, 2, 3, 5, 6, 4, 7, 10, 11, 0, 8, 9];

/// FUN_00040e14: whether a bonus rule's condition (line +0x25) holds against battle character `chr`.
fn condition(cond: i8, chr: usize) -> bool {
    match cond {
        1..=11 => CODE[chr] == cond as i16,
        12 => true,
        13 => matches!(chr, 0 | 7),
        14 => matches!(chr, 1..=6 | 8 | 10 | 11),
        15 => matches!(chr, 2 | 3 | 8 | 10 | 11),
        16 => matches!(chr, 0 | 1 | 4..=7),
        17 => matches!(chr, 2 | 6 | 8),
        _ => false,
    }
}

/// A bonus rule table file (rules 1–3): u32 count, then rows of 10 (s16 character code, s16 card + 1).
pub fn bonus_table(d: &[u8]) -> Vec<[[i16; 2]; 10]> {
    let s = |o: usize| i16::from_le_bytes([d[o], d[o + 1]]);
    (0..i32_at(d, 0) as usize)
        .map(|r| std::array::from_fn(|k| [s(4 + r * 40 + k * 4), s(6 + r * 40 + k * 4)]))
        .collect()
}

/// Which value a bonus rule changes: the push (FUN_0003e610), the gauge gain (FUN_0003ea38) or the drain
/// (FUN_0003ed70).
#[derive(Clone, Copy, PartialEq)]
enum Term {
    Push,
    Gain,
    Drain,
}

/// FUN_0004d150: a line's strength against character `against`, int(strength × against% / 100).
pub fn strength(line: &TalkLine, against: usize) -> i32 {
    line.strength as i32 * line.against[against] as i32 / 100
}

impl Battle {
    pub fn new(chr: [usize; 2]) -> Battle {
        Battle {
            chr,
            ..Default::default()
        }
    }

    /// A normal card (choice 1): the bar moves by int(strength × against% / 100 × factor) towards the other
    /// side's end, and the gauge gains int(power × factor). Returns the factor.
    pub fn play(&mut self, side: usize, line: &TalkLine) -> f32 {
        let f = self.push(side, line, false, false, 100);
        self.gain(side, line, f);
        f
    }

    /// FUN_0003af30: the attacker gains power × factor, then the defender loses +0x18 × factor, each after the
    /// bonus rule; then the play counts as run to its end (FUN_0003cf94).
    fn gain(&mut self, side: usize, line: &TalkLine, f: f32) {
        let power = self.bonus(side, line, line.power as i32, Term::Gain);
        self.gauge[side] = (self.gauge[side] + (power as f32 * f) as i32).clamp(0, FULL);
        let o = 1 - side;
        let drain = self.bonus(side, line, line.drain as i32, Term::Drain);
        self.gauge[o] = (self.gauge[o] - (drain as f32 * f) as i32).clamp(0, FULL);
        self.ran(side);
    }

    /// FUN_0003cf94: the line now playing ran to its scene's end.
    fn ran(&mut self, side: usize) {
        if let Some(p) = self.history[side].first_mut() {
            p.1 = true;
        }
    }

    /// FUN_0003e610 / FUN_0003ea38 / FUN_0003ed70: the line's bonus rule applied to `v`, when its condition holds
    /// against the opponent. The line playing is the history's first entry.
    fn bonus(&self, side: usize, line: &TalkLine, v: i32, term: Term) -> i32 {
        let o = self.chr[side ^ 1];
        if line.bonus == 0 || !condition(line.cond, o) {
            return v;
        }
        let h = &self.history[side];
        let same = |i: &usize| h[*i].0 == line.index;
        // rules 10–18 count this play and each earlier one of the line that ran to its end
        let count = (0..h.len())
            .filter(|i| same(i) && (h[*i].1 || *i == 0))
            .count();
        match (line.bonus, term) {
            // the opponent's last card is in the rule table's column +0x26 − 1, under the opponent's code
            (r @ 1..=3, _) => {
                let card = self.seen[side].map_or(0, |l| l as i16 - first_card_line(o) as i16 + 1);
                let hit = usize::try_from(line.bonus_arg - 1).is_ok_and(|k| {
                    k < 10
                        && self.tables[side]
                            .iter()
                            .any(|row| row[k] == [CODE[o], card])
                });
                let m = [2.0, 3.0, 10.0][r as usize - 1];
                if hit { (v as f32 * m) as i32 } else { v }
            }
            // × the factor for each earlier play of the line that ran to its end
            (r @ 4..=6, _) => {
                let m = [1.2, 1.5, 2.0][r as usize - 4];
                (1..h.len())
                    .filter(|i| same(i) && h[*i].1)
                    .fold(v, |v, _| (v as f32 * m) as i32)
            }
            (r @ 10..=12, Term::Push) if count > [8, 6, 4][r as usize - 10] => 4000,
            (r @ 13..=15, Term::Gain) if count % [7, 5, 3][r as usize - 13] == 0 => 2000,
            // −2000 drained: the defender's gauge fills
            (r @ 16..=18, Term::Drain) if count % [5, 4, 3][r as usize - 16] == 0 => -2000,
            // shortcut: rule 9 (a chain of rule 7 and 8 lines) is not modelled; no line file has rules 7–9
            _ => v,
        }
    }

    /// FUN_0003d564: a special can start (a full gauge, none used yet).
    pub fn can_special(&self, side: usize) -> bool {
        self.gauge[side] >= FULL && !self.used[side]
    }

    /// A card or first combo line cut by the defender's interrupt (states 3–5 go to 0xF): the bar's 30-frame move
    /// from frame 30 freezes at frame 48, 60 % of the way (FUN_00037114; seen in tests 55 and 57); no gauge is gained
    /// and no reply follows. Returns the factor.
    pub fn cut(&mut self, side: usize, line: &TalkLine, combo: bool) -> f32 {
        self.push(side, line, combo, false, 60)
    }

    /// A cut-in card (choice 3, FUN_0003cc30, state 5): gauge − 100, then a push with the line's cut-in percent
    /// (FUN_0004d150's last argument), matched against the cut card; the gauge rises as for a card. Returns the factor.
    pub fn cut_in(&mut self, side: usize, line: &TalkLine) -> f32 {
        self.gauge[side] = (self.gauge[side] - 100).max(0);
        let f = self.push(side, line, false, true, 100);
        self.gain(side, line, f);
        f
    }

    /// A combo's line (choice 2): the push also takes the line's combo% against the defender; no gauge is gained.
    /// The defender's last line stays the one the whole combo is matched against. Returns the factor.
    pub fn combo_line(&mut self, side: usize, line: &TalkLine) -> f32 {
        let f = self.push(side, line, true, false, 100);
        self.ran(side);
        f
    }

    /// FUN_0003a7e0 -> FUN_0004d150: int(strength × against% / 100) (a cut-in's strength first × its +0x22 / 100), for
    /// a combo line × combo% / 100, then the bonus rule, then × the type factor against the defender's last line.
    /// The line joins the history first, as its scene starts. `share` is the percent of the bar's move that lands
    /// (C division, toward 0).
    fn push(&mut self, side: usize, line: &TalkLine, combo: bool, cut_in: bool, share: i32) -> f32 {
        let (f, o) = (factor(line.kind, self.last[side ^ 1]), self.chr[side ^ 1]);
        self.history[side].insert(0, (line.index, false));
        self.history[side].truncate(30);
        let mut base = if cut_in {
            line.strength as i32 * line.cut_pct as i32 / 100 * line.against[o] as i32 / 100
        } else {
            strength(line, o)
        };
        if combo {
            base = base * line.combo_pct[o] as i32 / 100;
        }
        let base = self.bonus(side, line, base, Term::Push);
        self.seen[side ^ 1] = Some(line.index);
        let push = (base as f32 * f) as i32;
        self.push = push;
        let to = (self.bar + if side == 0 { push } else { -push }).clamp(-END, END);
        self.bar += (to - self.bar) * share / 100;
        self.last[side] = Some(line.kind);
        f
    }

    /// A special (FUN_000394d4, FUN_0003a7e0): the gauge empties, then up to three timed presses (ID14307). Each
    /// landed press pushes the bar toward the other side's end: 667 for presses 1 and 2 (stopping at ±999), 2000
    /// for press 3 (a win). Each push gives the defender 125 gauge. The first missed press ends it. Returns the
    /// presses landed. `hit` is asked for each press with the battle as it stands before the press.
    pub fn special<P: Into<Pressed>>(
        &mut self,
        side: usize,
        mut hit: impl FnMut(usize, &Battle) -> P,
    ) -> usize {
        self.gauge[side] = 0;
        self.used[side] = true;
        for press in 1..=3 {
            match hit(press, self).into() {
                Pressed::Miss => return press - 1,
                Pressed::Hit => {}
                // FUN_000361d8: the counter's race. Both gauges empty and the defender's +0x28 is set (FUN_0003ceac);
                // a won race counts as the press landed (FUN_0003a7e0 with 1)
                Pressed::Race(won) => {
                    self.gauge = [0, 0];
                    self.used[side ^ 1] = true;
                    if !won {
                        // the defender's special starts instead (FUN_0003c970); the bar stays off the attacker's end
                        let cap = END - 1;
                        self.bar = if side == 0 {
                            self.bar.min(cap)
                        } else {
                            self.bar.max(-cap)
                        };
                        return press - 1;
                    }
                }
            }
            let push = if press == 3 { 2000 } else { 667 };
            let bar = self.bar + if side == 0 { push } else { -push };
            let cap = if press == 3 { END } else { END - 1 };
            self.bar = bar.clamp(-cap, cap);
            self.gauge[side ^ 1] = (self.gauge[side ^ 1] + 125).min(FULL);
        }
        3
    }

    /// Whether the defender's reply (slot 9, state 6) follows the last card or combo line: a push of 300 or more
    /// that did not end the round (FUN_0003a7e0's result; states 3, 4 and 5). Live: the reply followed TUB's pushes of
    /// 331 and 302 and none of the pushes under 300 (test 55).
    pub fn replies(&self) -> bool {
        self.push.abs() >= 300 && self.winner().is_none()
    }

    /// FUN_0003b210: the winning side once the bar is at an end.
    pub fn winner(&self) -> Option<usize> {
        match self.bar {
            END => Some(0),
            b if b == -END => Some(1),
            _ => None,
        }
    }

    /// Both players are out of cards: the bar goes to the end its sign points at (a tie goes to side 0).
    pub fn out_of_cards(&mut self) {
        self.bar = if self.bar >= 0 { END } else { -END };
    }
}

/// FUN_000e9aec(32): the game's random numbers, a 32-bit shift register (0x17F3F0) stepped once per bit.
pub struct Rng(pub u32);

impl Rng {
    pub fn next(&mut self) -> u32 {
        for _ in 0..32 {
            let x = self.0;
            self.0 = (x << 1) | ((x >> 31) ^ ((x >> 4) & 1));
        }
        self.0.wrapping_sub(1)
    }
}

/// A player's deck and hand (player +0x3C deck, +0x30C next position, +0x310 hand of deck positions).
pub struct Hand {
    pub deck: Vec<i32>,
    dealt: Vec<bool>,
    /// deck entry +0xC: played as a combo's later line, so never dealt
    used: Vec<bool>,
    next: usize,
    pub slots: [Option<usize>; 3],
    /// player +0x5CC: draw a random undealt card (every player, FUN_0003c048) instead of the next one (the CPU
    /// of a story battle, FUN_0003d184)
    random: bool,
}

impl Hand {
    pub fn new(deck: Vec<i32>, random: bool) -> Hand {
        Hand {
            dealt: vec![false; deck.len()],
            used: vec![false; deck.len()],
            deck,
            next: 0,
            slots: [None; 3],
            random,
        }
    }

    /// FUN_00040050: every empty slot, in order, gets the next undealt deck position or a random one.
    pub fn refill(&mut self, rng: &mut Rng) {
        for i in 0..3 {
            if self.slots[i].is_some() {
                continue;
            }
            let pos = if self.random {
                let left: Vec<usize> = (0..self.deck.len()).filter(|&p| self.open(p)).collect();
                (!left.is_empty()).then(|| left[rng.next() as usize % left.len()])
            } else {
                let p = (self.next..self.deck.len()).find(|&p| self.open(p));
                self.next = p.map_or(self.deck.len(), |p| p + 1);
                p
            };
            if let Some(p) = pos {
                self.dealt[p] = true;
            }
            self.slots[i] = pos;
        }
    }

    fn open(&self, pos: usize) -> bool {
        !self.dealt[pos] && !self.used[pos]
    }

    /// FUN_00040494: the deck position of the line after `line` in a combo. It needs a gauge of 100. Of the open
    /// positions from +0x30C that hold a combo line not yet in this combo (`done`, player +0x438): the same combo
    /// with the smallest higher step (the first on a tie), else the first line of any combo past step 1.
    pub fn next_line<'a>(
        &self,
        line: &TalkLine,
        gauge: i32,
        done: &[i32],
        line_of: impl Fn(i32) -> &'a TalkLine,
    ) -> Option<usize> {
        if gauge < 100 {
            return None;
        }
        let open = (self.next..self.deck.len()).filter(|&p| {
            self.open(p) && line_of(self.deck[p]).combo != 0 && !done.contains(&self.deck[p])
        });
        let step = |p: usize| line_of(self.deck[p]).step;
        open.clone()
            .filter(|&p| line_of(self.deck[p]).combo == line.combo && step(p) > line.step)
            .min_by_key(|&p| step(p))
            .or_else(|| open.clone().find(|&p| step(p) > 1))
    }

    /// The combo's next line is played from the deck (entry +0xC).
    pub fn use_line(&mut self, pos: usize) -> i32 {
        self.used[pos] = true;
        self.deck[pos]
    }

    /// The card in a slot; the slot is left empty.
    pub fn play(&mut self, slot: usize) -> Option<i32> {
        self.slots[slot].take().map(|p| self.deck[p])
    }

    pub fn is_empty(&self) -> bool {
        self.slots.iter().all(Option::is_none)
    }

    /// FUN_000407b4, a story battle's CPU (player +0x5A4): the slot holding the earliest deck position, so in a
    /// battle's first round (drawn in order) the deck plays in order. Its combo roll (AI record +0x14) comes first.
    pub fn oldest(&self) -> Option<usize> {
        (0..3)
            .filter(|&i| self.slots[i].is_some())
            .min_by_key(|&i| self.slots[i])
    }
}

/// A CPU's AI record (ID14282: u32 count, then 0x28-byte records), odds in percent.
#[derive(Default)]
pub struct Ai {
    /// +2: counter another player's special (FUN_00030628)
    pub counter: i16,
    /// +4: make the next race prompt, each frame of a counter's race (FUN_00031438)
    pub race: i16,
    /// +6: start a special with a full gauge (FUN_0003e3a4)
    pub special: i16,
    /// +8, +0xA, +0xC: land the special's timed press 1, 2, 3 (FUN_00030efc)
    pub press: [i16; 3],
    /// +0x10, +0x12: cut in (FUN_0003e3a4) on a card, on a combo
    pub cut_in: [i16; 2],
    /// +0x14: start a combo when a hand card can (FUN_000407b4)
    pub combo: i16,
    /// +0x16, +0x18, +0x1A: land a combo's button sequence with 0, 1, 2 or more lines queued (FUN_00030c88)
    pub sequence: [i16; 3],
}

/// FUN_0004cdf4 -> FUN_0004d818. Every used setup has mode 2, so the other battles also come here (their own groups,
/// read by FUN_0004cf7c, are never used). Five records from 0x10 + (chapter − 1) × 0x14 + battle × 5, from 0xB in
/// chapter 0, from 0 otherwise (the other battles, chapter −1). FUN_0004cdb0 turns the rounds won (setup +0x134 +
/// side × 4) into the ids looked for: 5 when both sides have won a round, 4 when only the CPU has, 3 when only its
/// opponent has; then 6. `won` is [the CPU's, its opponent's].
pub fn ai_record(table: &[u8], chapter: i32, battle: i32, won: [i32; 2]) -> Option<Ai> {
    let base = match (chapter, battle) {
        (0, _) => 0xB,
        (1..=5, 0..=3) => 0x10 + (chapter - 1) * 0x14 + battle * 5,
        _ => 0,
    } as usize;
    let first = match (won[0] > 0, won[1] > 0) {
        (true, true) => 5,
        (true, false) => 4,
        (false, true) => 3,
        (false, false) => 6,
    };
    let s =
        |r: usize, o: usize| i16::from_le_bytes([table[4 + r * 0x28 + o], table[5 + r * 0x28 + o]]);
    let r = [first, 6]
        .into_iter()
        .find_map(|id| (base..base + 5).find(|&r| s(r, 0) == id))?;
    Some(Ai {
        counter: s(r, 2),
        race: s(r, 4),
        special: s(r, 6),
        press: [s(r, 8), s(r, 0xA), s(r, 0xC)],
        cut_in: [s(r, 0x10), s(r, 0x12)],
        combo: s(r, 0x14),
        sequence: [s(r, 0x16), s(r, 0x18), s(r, 0x1A)],
    })
}

/// A battle setup (0x128 bytes): the characters of side 0 and 1, the chapter, the other-battle index (-1 for a
/// story battle), the battle number and the tutorial flag.
pub struct Setup {
    /// word 0: 2 = a story battle
    pub mode: i32,
    pub chr: [usize; 2],
    /// words 4 and 5: each side's model; side 1's 29 turns the CPU's specials off (FUN_0003d1ac, player +0x5A8)
    pub models: [i32; 2],
    /// word 6: the stage (1 = CLS in the tutorial)
    pub stage: usize,
    pub chapter: i32,
    pub other: i32,
    pub battle: i32,
    pub tutorial: bool,
}

/// The battle's BGM: an entry of registry category 29 (0-30 BGM, 31 + stage the stage ambience). A story battle
/// (mode 2, FUN_00033520): chapter 0 -> 8, chapters 1-5 by battle (FUN_00034498), else the other battle's
/// (FUN_00033be0). shortcut: other modes (FUN_00033a28, by a scene-player word not decoded) give none
pub fn bgm(s: &Setup) -> Option<usize> {
    const STORY: [[usize; 4]; 5] = [
        [0x13, 0xF, 0xB, 0x10],
        [0xB, 0xD, 8, 0x11],
        [0xD, 0xB, 0xF, 0x13],
        [9, 0xC, 0xF, 0x12],
        [0xB, 10, 0xC, 0x14],
    ];
    match (s.mode, s.chapter, s.other) {
        (2, 0, _) => Some(8),
        (2, 1..=5, _) => STORY[s.chapter as usize - 1]
            .get(usize::try_from(s.battle).ok()?)
            .copied(),
        (2, -1, 0 | 1) => Some(0x13),
        (2, -1, 2) => Some(0xE),
        (2, -1, 3) => Some(0x17),
        _ => None,
    }
}

/// EBOOT file offset of an address
const F: usize = 0xC0;

/// Setup "CH:BT" (story, 0x14D308 + ch × 0x4A0 + bt × 0x128) or "other:N" (0x14EEC8 + n × 0x128).
pub fn setup(eboot: &[u8], arg: &str) -> Setup {
    let (a, b) = arg.split_once(':').expect("--battle CH:BT or other:N");
    let n: usize = b.parse().expect("--battle number");
    let adr = if a == "other" {
        0x14EEC8 + n * 0x128
    } else {
        0x14D308 + a.parse::<usize>().expect("--battle chapter") * 0x4A0 + n * 0x128
    };
    let w = |i: usize| i32_at(eboot, adr + F + 4 * i);
    Setup {
        mode: w(0),
        chr: [w(2) as usize, w(3) as usize],
        models: [w(4), w(5)],
        stage: w(6) as usize,
        chapter: w(7),
        other: w(8),
        battle: w(9),
        tutorial: w(10) != 0,
    }
}

/// Talk line files holding story decks (talk db slots 11-17), indexed by the deck map's file number.
pub const STORY_DECKS: [u32; 7] = [14293, 14284, 14299, 14302, 14309, 14287, 14280];
/// Opponent decks of the other battles (talk db slots 18-21).
pub const OTHER_DECKS: [u32; 4] = [14290, 14312, 14296, 14305];

/// Deck table file of each battle character (talk db slots 11-21, FUN_0004c5d4's switch); 9 is unused.
const CHR_DECKS: [u32; 12] = [
    14293, 14284, 14299, 14302, 14309, 14287, 14280, 14296, 14305, 0, 14290, 14312,
];

/// FUN_0002e944 (new game) -> FUN_0004c5d4: the character's deck `n` (0-2) in a new save as (deck file, column),
/// from the table of 12 × 18 columns at 0x150B80. The save keeps three decks per character
/// (`*(0x176320) + 0xC0 + chr × 0x16C`: the current deck number, then 3 × 30 cards) and a battle deals the current one.
pub fn new_game_deck(eboot: &[u8], chr: usize, n: usize) -> Option<(u32, usize)> {
    let col = i32_at(eboot, 0x150B80 + F + 4 * (chr * 18 + n));
    (col >= 0 && CHR_DECKS[chr] != 0).then(|| (CHR_DECKS[chr], col as usize))
}

/// FUN_0004c988: the story deck of chapter `ch`, battle `bt` as (deck file, column), from the map at 0x176DEC.
pub fn story_deck(eboot: &[u8], ch: i32, bt: i32) -> Option<(u32, usize)> {
    let o = 0x176DEC + F + 8 * (ch * 4 + bt) as usize;
    let (file, col) = (i32_at(eboot, o), i32_at(eboot, o + 4));
    (0..7)
        .contains(&file)
        .then(|| (STORY_DECKS[file as usize], col as usize))
}

/// A deck table column: u32 30, then 30 rows of 20 s16; a value - 1 is a card (its line minus the system lines).
pub fn deck(table: &[u8], col: usize) -> Vec<i32> {
    (0..30)
        .map(|r| {
            i16::from_le_bytes([table[4 + r * 40 + col * 2], table[5 + r * 40 + col * 2]]) as i32
                - 1
        })
        .collect()
}

/// FUN_0004b2ac: a line that starts a combo (+0x1C set, step 1) with the gauge at its cost (+0x1A) or more. The
/// cost is only a threshold.
pub fn starts_combo(line: &TalkLine, gauge: i32) -> bool {
    line.combo != 0 && line.step == 1 && line.cost as i32 <= gauge
}

/// FUN_000301f8: a combo's button sequence: 2 + (line +0x1E: up to 2 → 0, 3 → 1, 4 → 2, more → 3) buttons, each
/// one random number & 3 (△ ○ ✕ □).
pub fn sequence(class: u8, rng: &mut Rng) -> Vec<u32> {
    // the game reads +0x1E as a signed char
    let n = 2 + match class as i8 {
        ..=2 => 0,
        3 => 1,
        4 => 2,
        _ => 3,
    };
    (0..n).map(|_| rng.next() & 3).collect()
}

/// A special's timed press (docs/battle-flow.md): the button (its key is button % 7: △ ○ ✕ □ L R L+R; 7 and up
/// is the wide window), the frame it is due on, counted from the press scene's start, the window's width, and the
/// press's number, 1–3 (the attacker's step, player+0x24, which FUN_000307c8 keeps at +0x60).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Press {
    pub button: i32,
    pub frame: i32,
    pub width: i32,
    pub n: i32,
}

impl Press {
    pub fn wide(&self) -> bool {
        self.button >= 7
    }
    pub fn key(&self) -> i32 {
        self.button % 7
    }
    /// FUN_0003075c: frame − width < t < frame + 2, or frame − 39 < t < frame + width for the wide window (t and
    /// frame both scene frames, see `presses`).
    pub fn open(&self, t: i32) -> bool {
        if self.wide() {
            self.frame - 39 < t && t < self.frame + self.width
        } else {
            self.frame - self.width < t && t < self.frame + 2
        }
    }
    /// The first frame after the window: a press not made by then is missed.
    pub fn end(&self) -> i32 {
        self.frame + if self.wide() { self.width } else { 2 }
    }
    /// A key pressed at frame t: inside the window the right key lands and a wrong one misses; outside it the right
    /// key misses and a wrong one does nothing (None).
    pub fn judge(&self, key: i32, t: i32) -> Option<bool> {
        let right = key == self.key();
        if self.open(t) {
            Some(right)
        } else {
            right.then_some(false)
        }
    }
}

/// ID14307's record of each battle character: the talk db order (KYM HTG MYO KAN NAD TUB BLK KRN TUK MEM SNB).
const PRESS_RECORD: [usize; 12] = [0, 1, 2, 4, 5, 3, 6, 9, 10, 0, 7, 8];

/// The three timed presses of battle character `chr`'s special: ID14307 is a u32 count, then 36-byte records of
/// three `{button, frame, width}` s32 triples. The frame counts the press's own updates, which run one ahead of the
/// scene's frame (t = the scene's frame + 1, test 55), so `Press::frame` is the scene frame it is due on: one less.
pub fn presses(table: &[u8], chr: usize) -> [Press; 3] {
    let w = |i: usize| i32_at(table, 4 + PRESS_RECORD[chr] * 36 + 4 * i);
    [0, 1, 2].map(|p| Press {
        button: w(3 * p),
        frame: w(3 * p + 1) - 1,
        width: w(3 * p + 2),
        n: p as i32 + 1,
    })
}

/// FUN_0004b6a4: the talk line a special starts with: 36 for side 0, 37 for a side 1 played by hand, 38 for a CPU.
/// The press scenes are lines 0, 1 and 2, and line 3 ends a special whose three presses landed.
pub fn special_line(side: usize, cpu: bool) -> usize {
    match (side, cpu) {
        (_, true) => 38,
        (0, _) => 36,
        _ => 37,
    }
}

/// FUN_0004b85c: the defender's line as its counter lands (slots 29 / 30, played by FUN_00036a44 before the race):
/// 33 for side 0, 34 for a side 1 played by hand, 35 for a CPU.
/// shortcut: character 9 gets 33 here and 36 in `special_line` whatever its side (both functions' default case)
pub fn counter_line(side: usize, cpu: bool) -> usize {
    special_line(side, cpu) - 3
}

/// Whether `line` is a special's start line or a counter line (`special_line`, `counter_line`: 33–38), which start
/// the speaker's used-up mark on the gauge (FUN_0003cdc0, FUN_0003ceac; `hud::Shown::mark`). Card lines come after
/// the system lines, so none of them falls in this range.
pub fn marks_used(line: usize) -> bool {
    (33..=38).contains(&line)
}

/// FUN_00036abc / FUN_00036b3c: the line the local side's character says after a race (slots 31–38, FUN_00037608:
/// lines 39–42, FUN_0004b9bc–FUN_0004ba40): 41 for a won race and 42 for a lost one when it attacked, 39 for a won
/// one and 40 for a lost one when it defended. State 0xE waits for its end.
pub fn race_line(attacked: bool, won: bool) -> usize {
    match (attacked, won) {
        (true, true) => 41,
        (true, false) => 42,
        (false, true) => 39,
        (false, false) => 40,
    }
}

/// FUN_0004bd6c: the defender's reply (slot 9): 53 for KYM, 44 for every other character.
pub fn reply_line(chr: usize) -> usize {
    if chr == 0 { 53 } else { 44 }
}

/// Slot 14's line at a round's end (FUN_00037eac, event 5): the loser's. 18 + `random` % 3 while the match goes on
/// (FUN_0004c4dc), 12 + `random` % 3 once it is lost (FUN_0004c364), and always 46 for KAN as KAB (model 29).
/// The reversal (KYM, FUN_0003b210) plays event 7's line instead; the engine has no reversal.
pub fn lost_line(chr: usize, model: i32, last: bool, random: u32) -> usize {
    match (chr, model) {
        (5, 29) => 46,
        _ => (if last { 12 } else { 18 }) + (random % 3) as usize,
    }
}

/// Whether `line` of battle character `chr` is one of `lost_line`'s; no other scene of a match plays them.
pub fn ends_round(chr: usize, line: usize) -> bool {
    matches!(line, 12..=14 | 18..=20) || (chr, line) == (5, 46)
}

/// Updates from the one a scene is finished on (`scene::finished`), every update logged (tests 96–99): to state 6 or
/// 0xF, which raises the attacker's gauge; to the next turn's state 0, which takes the subtitle down; and to state 1,
/// which opens side 0's hand. From the choice (state 2) to its scene's frame 0 it is `CHOICE` (84 times), from a
/// special's (state 8) `SPECIAL` (32 times).
pub const SETTLE: u32 = 2;
pub const TURN: u32 = 3;
pub const HAND: u32 = 4;
pub const CHOICE: u32 = 4;
pub const SPECIAL: u32 = 2;

/// Updates from the one a scene is finished on to the next scene's frame 0 (every update logged, tests 96–99).
/// `last` and `next` are a side and its line, `combo` the next card's place in its combo (0 for a single card).
/// shortcut: a choice of side 0's takes no longer than a CPU's; the window waits for the player's
pub fn gap(chr: [usize; 2], last: (usize, usize), next: (usize, usize), combo: usize) -> u32 {
    let reply = |(side, line): (usize, usize)| line == reply_line(chr[side]);
    match next.1 {
        // logged 5 times with 17 and 4 times with 18; the game asks for the line 1 update later in some rounds
        l if ends_round(chr[next.0], l) => 17,
        _ if reply(next) => 4,
        // a special decided before the turn, a CPU's or after a race, skips state 1 (12 of 12 times)
        38 => 6,
        36 | 37 if (39..=42).contains(&last.1) => 6,
        // side 0's own waits for its key, which leads to state 8 as fast as a card's to state 2 (4 updates both)
        36 | 37 => TURN + CHOICE + SPECIAL,
        // the same turn's next line: a press, line 3 or 4, a counter, a combo's next line
        0..=4 | 33..=35 => 3,
        _ if combo > 1 => 3,
        // side 1's card after its own reply skips state 1 (3 of 3 times; why is not yet known)
        _ if next.0 == 1 && last.0 == 1 && reply(last) => 8,
        _ => 11,
    }
}

/// The frames of a card or first combo line cut by a cut-in card, and of a card or a missed press's line 4 cut by a
/// special. In both, state 0xF swaps the sides on frame 46. The cut-in then goes through state 2, whose card starts
/// 4 updates later, and the special through state 8, which starts its line 2 later: 52 and 50 frames, with every
/// update logged (tests 94, 98 and 99).
pub const CUT: u32 = 52;
pub const SPECIAL_CUT: u32 = 50;

/// A CPU defender's interrupt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cut {
    /// △ (choice 4): its special, at once after a cut card, after a combo and its reply otherwise
    Special,
    /// □ (choice 3) on this hand slot: a cut-in card, played at once
    CutIn(usize),
}

/// FUN_0003f0b8 -> FUN_0003e3a4: what CPU side `cpu` does, once, 45 frames into the attacker's card or first combo line
/// (`line`; mode 4 from FUN_0003c654). The special: `specials` (a CPU against KYM, setup word 5 not 29), FUN_0003d564,
/// then a roll of AI +6. Otherwise, if `line` can be cut into (+0x20 = 0), a roll of AI +0x10 (+0x12 on a combo), then
/// a random hand slot among the cut-in cards (+0x1F) whose +0x1A the gauge reaches; none, nothing (the roll is spent).
#[allow(clippy::too_many_arguments)]
pub fn interrupt(
    b: &Battle,
    cpu: usize,
    specials: bool,
    line: &TalkLine,
    combo: bool,
    ai: &Ai,
    hand: [Option<&TalkLine>; 3],
    rng: &mut Rng,
) -> Option<Cut> {
    let mut roll = |odds: i16| ((rng.next() % 100) as i32) < odds as i32;
    if specials && b.can_special(cpu) && roll(ai.special) {
        return Some(Cut::Special);
    }
    if line.uncut != 0 || !roll(ai.cut_in[combo as usize]) {
        return None;
    }
    let ok: Vec<usize> = (0..3)
        .filter(|&i| hand[i].is_some_and(|l| l.cut_in != 0 && b.gauge[cpu] >= l.cost as i32))
        .collect();
    (!ok.is_empty()).then(|| Cut::CutIn(ok[rng.next() as usize % ok.len()]))
}

/// What side 0 is asked to press during a scene: a special's timed press, a combo's buttons (△ ○ ✕ □ as 0-3), or
/// a counter's race: its 12 prompts, the CPU's advances (frames from the race's start) and the scene frame its
/// widget starts on (`start`: the counter line's end, FUN_00036064 waits for it; set by the renderer).
#[derive(Clone, Debug, PartialEq)]
pub enum Input {
    Press(Press),
    Sequence(Vec<u32>),
    Race {
        prompts: Vec<u32>,
        rival: Vec<u32>,
        start: u32,
    },
}

impl Input {
    /// The scene frame a race's frame 0 falls on: its widget's start, then `RACE_INTRO`.
    pub fn race_intro(&self) -> Option<u32> {
        match self {
            Input::Race { start, .. } => Some(start + RACE_INTRO),
            _ => None,
        }
    }

    /// The scene frame a race stops on: the frame after the CPU's 12th advance, else its 240 frames
    /// (FUN_0007319c).
    pub fn race_end(&self) -> Option<u32> {
        match self {
            Input::Race { rival, .. } => {
                Some(self.race_intro()? + rival.get(11).map_or(RACE, |&f| f + 1))
            }
            _ => None,
        }
    }

    /// This input with a race's widget starting on scene frame `start`.
    pub fn starting_at(mut self, at: u32) -> Input {
        if let Input::Race { start, .. } = &mut self {
            *start = at;
        }
        self
    }
}

/// The engine's own side 0's race (port-only): one prompt every 3 frames from the race's start.
pub const AUTO_RACE: [u32; 12] = [0, 3, 6, 9, 12, 15, 18, 21, 24, 27, 30, 33];

/// How a special's press went: missed, landed, or countered and raced (won or lost).
pub enum Pressed {
    Miss,
    Hit,
    Race(bool),
}

impl From<bool> for Pressed {
    fn from(hit: bool) -> Pressed {
        if hit { Pressed::Hit } else { Pressed::Miss }
    }
}

/// The counter's race: the race widget's anim 0x3A runs frames 0–240 (FUN_0007319c), and stops early when a side
/// has made its 12 (FUN_00072418). Race frames count from the end of its start (`RACE_INTRO`).
pub const RACE: u32 = 240;

/// The race widget's start (FUN_00072370, FUN_0007319c): anim 0x33 and a 30-frame wait, 0x36 and 0x37 for 30,
/// 0x38 for 60, then 0x39 to its end, 33 frames (test 69): the race's frame 0 is this many frames into its scene.
/// The prompts and the timer show one frame before it (test 99).
pub const RACE_INTRO: u32 = 153;

/// How long the race's result (0x34 won, 0x35 lost) shows before the battle goes on (FUN_000724b8: 0x2D).
pub const RACE_RESULT: u32 = 45;

/// FUN_00030a6c: the attacker's 12 race prompts, one random face button (the defender's have two swapped for another).
pub fn race_prompts(rng: &mut Rng) -> Vec<u32> {
    vec![rng.next() & 3; 12]
}

/// FUN_00031438 for a CPU: each race frame it makes its next prompt with its AI odds (+4), up to 12. Returns the frames.
pub fn cpu_race(odds: i16, rng: &mut Rng) -> Vec<u32> {
    let mut made = vec![];
    for t in 0..RACE {
        if made.len() == 12 {
            break;
        }
        if ((rng.next() % 100) as i32) < odds as i32 {
            made.push(t);
        }
    }
    made
}

/// FUN_00039854 / FUN_000361d8: whether the attacker wins the race, given each side's frames: the first to make all 12
/// wins (the attacker on the same frame), else the one that made more (the attacker on a tie).
pub fn race_won(attacker: &[u32], defender: &[u32]) -> bool {
    match (attacker.get(11), defender.get(11)) {
        (Some(a), Some(d)) => a <= d,
        (Some(_), None) => true,
        (None, Some(_)) => false,
        (None, None) => attacker.len() >= defender.len(),
    }
}

/// A hand card as side 0 sees it: its talk line, type, type factor against the opponent's last line, strength
/// against the opponent (int(strength × against% / 100), FUN_0004d150), and text.
#[derive(Clone)]
pub struct Card {
    pub line: usize,
    pub kind: i16,
    pub factor: f32,
    pub strength: i32,
    pub text: String,
    /// whether it can cut in on the other side's card and the gauge pays for it (FUN_0004b3b0)
    pub cut_in: bool,
}

impl Card {
    /// The `es_s_btl` tone playing it (○) plays (FUN_0003f5e8): 15 for a strength of 300 or more, else by its type
    /// matchup 2 (wins), 19 (loses) or 1 (even).
    pub fn tone(&self) -> i32 {
        if self.strength.abs() >= 300 {
            15
        } else if self.factor > 1.0 {
            2
        } else if self.factor < 1.0 {
            19
        } else {
            1
        }
    }
}

/// Side 0's turn (docs/battle-flow.md): play the card under the cursor (○), start a combo with it (□), or start a
/// special with a full gauge (△). Slots count from 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Choice {
    Card(usize),
    Combo(usize),
    Special,
}

/// Whether `c` can be played: any hand slot, a slot that can start a combo, or a full gauge. An empty slot can be
/// picked: ○ or the time-out on it plays no card (FUN_0003f5e8, NO_CARD_LINE; the time-out seen live, test 96).
pub fn allowed(c: Choice, hand: &[Option<Card>; 3], combos: &[usize], full: bool) -> bool {
    match c {
        Choice::Card(s) => s < hand.len(),
        Choice::Combo(s) => combos.contains(&s),
        Choice::Special => full,
    }
}

/// Side 0's decisions. `combos` are the slots that can start a combo; `full`: the gauge is full.
pub trait Me {
    /// Side 0's turn starts, the battle as it stands: the last card's gauge has risen (FUN_0003af30 at its scene's
    /// end, test 57), whether or not a reply was shown.
    fn turn(&mut self, _b: &Battle) {}
    fn choose(&mut self, hand: &[Option<Card>; 3], combos: &[usize], full: bool) -> Choice;
    /// Whether side 0 landed `input` (won the race), asked once its scene has been shown.
    /// shortcut: the engine's own side 0 (Auto) lands every press and sequence, and races one prompt every 3 frames
    fn landed(&mut self, input: &Input) -> bool {
        match input {
            Input::Race { rival, .. } => race_won(&AUTO_RACE, rival),
            _ => true,
        }
    }
}

/// The engine's own side 0: a special whenever it can, else the first combo, else the card with the best type factor
/// (the lowest slot on a tie). The scripted picks (--picks), if any, come first.
pub struct Auto(pub std::collections::VecDeque<Choice>);

impl Me for Auto {
    fn choose(&mut self, hand: &[Option<Card>; 3], combos: &[usize], full: bool) -> Choice {
        if let Some(c) = self.0.pop_front() {
            return c;
        }
        if full {
            return Choice::Special;
        }
        if let Some(&s) = combos.first() {
            return Choice::Combo(s);
        }
        let f = |i: usize| hand[i].as_ref().map(|c| c.factor);
        let best = (0..3)
            .filter(|&i| f(i).is_some())
            .max_by(|&i, &j| f(i).partial_cmp(&f(j)).unwrap().then(j.cmp(&i)));
        // with no card left its turn plays none, as ○ on an empty slot does
        Choice::Card(best.unwrap_or(0))
    }
}

/// --picks "1,c2,s": the card in slot 1 (○), a combo from slot 2 (□), a special (△); slots count from 1.
pub fn parse_picks(s: &str) -> std::collections::VecDeque<Choice> {
    let slot = |n: &str| {
        n.parse::<usize>()
            .ok()
            .filter(|n| (1..=3).contains(n))
            .map(|n| n - 1)
    };
    s.split(',')
        .map(|p| {
            let p = p.trim();
            match (p, p.strip_prefix('c')) {
                ("s", _) => Some(Choice::Special),
                (_, Some(n)) => slot(n).map(Choice::Combo),
                _ => slot(p).map(Choice::Card),
            }
            .unwrap_or_else(|| panic!("--picks: {p} is not 1-3, c1-c3 or s"))
        })
        .collect()
}

/// FUN_0003a0ec: a turn with no card (an empty slot picked, or no card left) plays slot 15/16 or the picked slot,
/// loaded with line −1, which FUN_00031a94 turns into system line 32. Its subtitle is "……" (text 1:7, FUN_0003706c),
/// with no banner, and the bar does not move (seen live, test 96). Battle character 9 would get line 21 instead; no
/// setup uses it (BATTLE[9] is empty).
pub const NO_CARD_LINE: usize = 32;

/// FUN_0004d0cc: system lines before the first deck line of a battle character (KYM 54, KAN 47, others 45).
pub fn first_card_line(chr: usize) -> usize {
    match chr {
        0 => 54,
        5 => 47,
        _ => 45,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(kind: i16, strength: i16, power: i16, chr_def: usize, pct: i16) -> TalkLine {
        let mut l = TalkLine {
            kind,
            strength,
            power,
            ..Default::default()
        };
        l.against[chr_def] = pct;
        l
    }

    /// The whole-battle trace (docs/battle-flow.md#checked): KYM (side 0) against TUB (side 1), TUB first.
    /// Every bar and gauge value below was read from the running game after each card.
    #[test]
    fn replay_traced_battle() {
        // (attacker battle character, type, strength, power, against% for the defender)
        #[rustfmt::skip]
        let cards: [(usize, i16, i16, i16, i16); 20] = [
            (4, 2, 230, 110, 120), (0, 1, 170, 100, 100), (4, 2, 210, 30, 120), (0, 0, 170, 130, 100),
            (4, 1, 230, 120, 120), (0, 1, 220, 130, 100), (4, 0, 210, 110, 120), (0, 2, 170, 100, 100),
            (4, 2, 210, 90, 120), (0, 2, 190, 50, 100), (4, 1, 210, 90, 120), (0, 1, 170, 130, 150),
            (4, 2, 210, 90, 120), (0, 2, 190, 130, 100), (4, 0, 210, 90, 120), (0, 1, 220, 130, 100),
            (4, 1, 230, 30, 120), (0, 2, 170, 100, 100), (4, 2, 210, 90, 120), (0, 2, 170, 100, 100),
        ];
        #[rustfmt::skip]
        let bars = [
            -331, -127, -328, -192, -412, -192, -494, -290, -542, -352,
            -654, -399, -600, -410, -611, -435, -711, -575, -827, -657,
        ];
        #[rustfmt::skip]
        let gauges = [
            [0, 132], [120, 132], [120, 156], [224, 156], [224, 252], [354, 252], [354, 384], [474, 384],
            [474, 474], [524, 474], [524, 582], [654, 582], [654, 654], [784, 654], [784, 726], [888, 726],
            [888, 756], [968, 756], [968, 846], [1000, 846],
        ];
        let mut b = Battle::new([0, 4]);
        for (i, &(chr, kind, strength, power, pct)) in cards.iter().enumerate() {
            let side = usize::from(chr == 4);
            b.play(side, &line(kind, strength, power, b.chr[side ^ 1], pct));
            assert_eq!((b.bar, b.gauge), (bars[i], gauges[i]), "card {i}");
        }
        assert_eq!(b.winner(), None);
        b.out_of_cards();
        assert_eq!(b.winner(), Some(1));
    }

    /// The two specials of the traced battle (battle_trace.py --draws run): KYM missed press 1; TUB landed press 1
    /// (the bar stopped at −999, KYM's gauge rose by 125) and missed press 2.
    #[test]
    fn traced_specials() {
        let mut b = Battle::new([0, 4]);
        (b.bar, b.gauge) = (-657, [1000, 846]);
        assert_eq!(b.special(0, |_, _| false), 0);
        assert_eq!((b.bar, b.gauge), (-657, [0, 846]));
        (b.bar, b.gauge) = (-818, [150, 1000]);
        assert_eq!(b.special(1, |press, _| press == 1), 1);
        assert_eq!((b.bar, b.gauge), (-999, [275, 0]));
        // the live press test: KYM landed press 1 (○ inside its window) and missed press 2 (○ 20 frames early)
        (b.bar, b.gauge) = (-657, [1000, 846]);
        assert_eq!(b.special(0, |press, _| press == 1), 1);
        assert_eq!((b.bar, b.gauge), (10, [0, 971]));
        b.bar = 0;
        // each press sees the bar its scene starts with
        let mut bars = vec![];
        assert_eq!(
            b.special(0, |_, b| {
                bars.push(b.bar);
                true
            }),
            3
        );
        assert_eq!(bars, [0, 667, 999]);
        assert_eq!(b.winner(), Some(0));
    }

    /// KYM's press 1, ○ due on 240 (width 8), and press 3, ○ in the wide window due on 139 (width 70).
    #[test]
    fn press_windows() {
        let p = Press {
            button: 1,
            frame: 240,
            width: 8,
            n: 1,
        };
        assert_eq!(
            (
                p.judge(1, 232),
                p.judge(1, 233),
                p.judge(1, 241),
                p.judge(1, 242)
            ),
            (Some(false), Some(true), Some(true), Some(false))
        );
        // a wrong key misses inside the window and does nothing outside it
        assert_eq!((p.judge(0, 236), p.judge(0, 200)), (Some(false), None));
        assert_eq!(p.end(), 242);
        let w = Press {
            button: 8,
            frame: 139,
            width: 70,
            n: 3,
        };
        assert_eq!((w.key(), w.wide(), w.end()), (1, true, 209));
        assert_eq!(
            (
                w.judge(1, 100),
                w.judge(1, 101),
                w.judge(1, 208),
                w.judge(1, 209)
            ),
            (Some(false), Some(true), Some(true), Some(false))
        );
        assert_eq!(special_line(0, false), 36);
        assert_eq!(special_line(1, true), 38);
        assert_eq!((counter_line(1, true), counter_line(0, false)), (35, 33));
        assert_eq!((race_line(true, true), race_line(true, false)), (41, 42));
        // TUB (battle character 4) reads record 5
        let mut t = vec![0u8; 4 + 11 * 36];
        for (i, v) in [1, 100, 8, 1, 223, 8, 1, 327, 8].iter().enumerate() {
            t[4 + 5 * 36 + 4 * i..][..4].copy_from_slice(&(*v as i32).to_le_bytes());
        }
        assert_eq!(
            presses(&t, 4)[2],
            Press {
                button: 1,
                frame: 326,
                width: 8,
                n: 3
            }
        );
    }

    /// Test 55's traces: TUB's special cut KYM's card 7 (line 61: 170 × 100 % × 1.2 = 204) at 60 %, −980 → −858,
    /// with no gauge; a cut-in card pays 100, pushes with its +0x22 and gains its power.
    #[test]
    fn cut_cards() {
        let mut b = Battle::new([0, 4]);
        (b.bar, b.gauge, b.last[1]) = (-980, [500, 1000], Some(2));
        let kym = line(1, 170, 70, 4, 100);
        assert_eq!(
            (b.cut(0, &kym, false), b.bar, b.gauge),
            (1.2, -858, [500, 1000])
        );
        let mut tub = line(1, 230, 30, 0, 120);
        tub.cut_pct = 120;
        b.bar = 0;
        b.cut_in(1, &tub);
        // 230 × 120 % = 276, × 120 % = 331, × 1.0 against type 1 = 331; gauge 1000 − 100 + 30
        assert_eq!((b.bar, b.gauge[1], b.push), (-331, 930, 331));
    }

    /// FUN_0003e610 / FUN_0003ea38 / FUN_0003ed70: the bonus rules on the push, the gain and the drain.
    #[test]
    fn bonus_rules() {
        let mut l = line(0, 100, 10, 4, 100);
        (l.index, l.cond) = (60, 12);
        // rule 4: ×1.2 for each earlier play that ran to its end; a cut play does not count
        l.bonus = 4;
        let mut b = Battle::new([0, 4]);
        b.last[1] = Some(0);
        b.play(0, &l);
        b.cut(0, &l, false);
        b.bar = 0;
        b.play(0, &l);
        // 100 × 1.2 (one earlier play ran), × 1.0 (type 0 against type 0)
        assert_eq!(b.bar, 120);
        // the condition: 6 is TUB's code, 1 KYM's
        l.cond = 1;
        b.bar = 0;
        b.play(0, &l);
        assert_eq!(b.bar, 100);
        // rule 3: ×10 when the opponent's last card is in the table's column +0x26 − 1 under its code
        (l.bonus, l.cond, l.bonus_arg) = (3, 12, 3);
        let mut b = Battle::new([0, 4]);
        let mut row = [[0; 2]; 10];
        row[2] = [6, 251];
        b.tables[0] = vec![row];
        (b.last[1], b.seen[0]) = (Some(0), Some(250 + 45));
        b.play(0, &l);
        assert_eq!((b.bar, b.push), (1000, 1000));
        b.seen[0] = Some(249 + 45);
        b.bar = 0;
        b.play(0, &l);
        assert_eq!(b.bar, 100);
        // rule 10: 4000 from the 9th play; rule 13: the gauge fills on every 7th; rule 16: the defender's on every 5th
        for (rule, plays, want) in [(10, 9, 4000), (13, 7, 1000), (16, 5, 1000)] {
            l.bonus = rule;
            let mut b = Battle::new([0, 4]);
            b.last[1] = Some(0);
            for _ in 0..plays {
                (b.bar, b.gauge) = (0, [0, 0]);
                b.play(0, &l);
            }
            assert_eq!(
                [b.push, b.gauge[0], b.gauge[1]][rule as usize / 3 - 3],
                want,
                "rule {rule}"
            );
        }
    }

    /// FUN_00039854 / FUN_000361d8: the race's winner, and what a race does to a special.
    #[test]
    fn counter_race() {
        let (all, late) = (
            (0..12).collect::<Vec<u32>>(),
            (100..112).collect::<Vec<u32>>(),
        );
        assert!(race_won(&all, &all)); // the same frame: the attacker
        assert!(!race_won(&late, &all));
        assert!(race_won(&[1, 2, 3], &[4, 5, 6])); // neither made 12: the attacker on a tie
        assert!(!race_won(&[1, 2], &[4, 5, 6]));
        let mut rng = Rng(1);
        assert_eq!(cpu_race(100, &mut rng), all);
        assert!(cpu_race(0, &mut rng).is_empty());
        // a lost race ends side 0's special at the press, with both gauges empty and the bar under 1000
        let mut b = Battle::new([0, 4]);
        (b.bar, b.gauge) = (500, [FULL, FULL]);
        let n = b.special(0, |press, _| {
            if press == 2 {
                Pressed::Race(false)
            } else {
                Pressed::Hit
            }
        });
        assert_eq!((n, b.bar, b.gauge, b.used), (1, 999, [0, 0], [true, true]));
        // a won race counts as the press landed
        let mut b = Battle::new([0, 4]);
        let n = b.special(0, |press, _| {
            if press == 1 {
                Pressed::Race(true)
            } else {
                Pressed::Hit
            }
        });
        assert_eq!((n, b.bar), (3, 1000));
    }

    /// FUN_0003af30: line +0x18 comes off the defender's gauge × the type factor; KYM's line 214 (−30) gives it.
    #[test]
    fn gauge_drain() {
        let mut b = Battle::new([0, 4]);
        (b.gauge, b.last[1]) = ([0, 900], Some(2));
        let mut l214 = line(1, 190, 50, 4, 100);
        l214.drain = -30;
        assert_eq!((b.play(0, &l214), b.gauge), (1.2, [60, 936]));
        (b.gauge, b.last[1]) = ([0, 990], Some(0));
        assert_eq!((b.play(0, &l214), b.gauge), (0.8, [40, 1000]));
    }

    /// FUN_0003e3a4: the special first (a full gauge not yet used), else a cut-in on a cuttable line, among the
    /// cut-in cards the gauge reaches.
    #[test]
    fn cpu_interrupts() {
        let ai = Ai {
            special: 100,
            cut_in: [100, 0],
            ..Default::default()
        };
        let mut b = Battle::new([0, 4]);
        b.gauge[1] = FULL;
        let (plain, mut cutter) = (line(0, 100, 0, 4, 100), line(0, 100, 0, 0, 100));
        (cutter.cut_in, cutter.cost) = (1, 750);
        let hand = [Some(&plain), None, Some(&cutter)];
        let mut rng = Rng(1);
        let mut ask = |b: &Battle, l: &TalkLine, specials, combo| {
            interrupt(b, 1, specials, l, combo, &ai, hand, &mut rng)
        };
        assert_eq!(ask(&b, &plain, true, false), Some(Cut::Special));
        b.used[1] = true;
        assert_eq!(ask(&b, &plain, true, false), Some(Cut::CutIn(2)));
        assert_eq!(ask(&b, &plain, false, true), None); // odds +0x12 = 0 on a combo
        let mut uncut = line(0, 100, 0, 4, 100);
        uncut.uncut = 1;
        assert_eq!(ask(&b, &uncut, false, false), None);
        b.gauge[1] = 749;
        assert_eq!(ask(&b, &plain, false, false), None);
    }

    /// The reply follows a push of 300 or more that did not end the round (test 55's live pushes).
    #[test]
    fn reply_after_big_pushes() {
        let at = |bar, push| Battle {
            bar,
            push,
            ..Battle::new([0, 4])
        };
        assert!(at(-331, 331).replies() && at(-654, -302).replies());
        assert!(!at(-328, 201).replies() && !at(-127, -201).replies());
        assert!(!at(-END, -302).replies());
    }

    /// The loser's line at a round's end: 18–20 while the match goes on, 12–14 once it is lost, 46 for KAB.
    #[test]
    fn round_lost_lines() {
        let l = |chr, model, last| [0, 1, 2, 3].map(|r| lost_line(chr, model, last, r));
        assert_eq!(l(0, 0, false), [18, 19, 20, 18]);
        assert_eq!(l(5, 5, true), [12, 13, 14, 12]);
        assert_eq!(l(5, 29, false), [46; 4]);
        for (chr, model) in [(0, 0), (4, 4), (5, 5), (5, 29)] {
            for line in [l(chr, model, false), l(chr, model, true)].concat() {
                assert!(ends_round(chr, line));
            }
            assert!(!ends_round(chr, reply_line(chr)));
        }
    }

    /// The waits logged in tests 96–99, KYM (side 0) against TUB.
    #[test]
    fn scene_gaps() {
        let g = |last, next, combo| gap([0, 4], last, next, combo);
        assert_eq!(g((0, 71), (1, 44), 0), 4); // a card, its reply
        assert_eq!(g((1, 44), (1, 60), 0), 8); // the replier's own card
        assert_eq!(g((0, 53), (0, 71), 0), 11); // side 0's
        assert_eq!(g((0, 71), (1, 60), 1), 11); // no reply, a combo's first line
        assert_eq!(g((1, 60), (1, 61), 2), 3);
        assert_eq!(g((1, 60), (0, 36), 0), 9);
        assert_eq!(g((0, 71), (1, 38), 0), 6);
        assert_eq!(
            [(36, 0), (0, 1), (1, 4), (2, 3)].map(|(a, b)| g((0, a), (0, b), 0)),
            [3; 4]
        );
        assert_eq!(g((0, 42), (1, 38), 0), 6);
        assert_eq!(g((0, 3), (1, 19), 0), 17);
    }

    /// TUB's hands in the same trace: a story CPU draws in order and plays its oldest card.
    #[test]
    fn story_cpu_plays_its_deck_in_order() {
        let deck = vec![0, 416, 4, 6, 8, 10, 5, 3, 7, 8, 9];
        let (mut h, mut rng) = (Hand::new(deck.clone(), false), Rng(1));
        h.refill(&mut rng);
        let hand = |h: &Hand| h.slots.map(|s| s.map_or(-1, |p| h.deck[p]));
        assert_eq!(hand(&h), [0, 416, 4]);
        let mut played = vec![];
        while let Some(slot) = h.oldest() {
            played.push(h.play(slot).unwrap());
            h.refill(&mut rng);
            if played.len() == 3 {
                assert_eq!(hand(&h), [6, 8, 10]); // traced: each new card takes the played card's slot
            }
        }
        assert_eq!(played, deck);
    }

    /// The live combo (docs/battle-flow.md#combos): KYM's lines 96 → 97 → 98 (combo 3, types 0, 1, 2) against TUB,
    /// whose last line was type 1. Bar −970 → −706 → −486 → −334; the gauge only lost 100 per landed sequence.
    #[test]
    fn traced_combo() {
        let combo = |kind, strength, step, cost| {
            let mut l = line(kind, strength, 150, 4, 100);
            (l.combo_pct[4], l.combo, l.step, l.cost) = (100, 3, step, cost);
            l
        };
        let lines = [
            combo(0, 220, 1, 500),
            combo(1, 220, 2, 0),
            combo(2, 190, 3, 0),
        ];
        let mut b = Battle::new([0, 4]);
        (b.bar, b.gauge, b.last[1]) = (-970, [600, 1000], Some(1));
        assert!(
            starts_combo(&lines[0], 600)
                && !starts_combo(&lines[0], 499)
                && !starts_combo(&lines[1], 600)
        );
        let mut h = Hand::new(vec![96, 0, 97, 98], true);
        let line_of = |c: i32| &lines[(c - 96).clamp(0, 2) as usize];
        let mut bars = vec![];
        let mut card = 96;
        let mut done = vec![];
        loop {
            b.combo_line(0, line_of(card));
            bars.push(b.bar);
            let Some(p) = h.next_line(line_of(card), b.gauge[0], &done, line_of) else {
                break;
            };
            card = h.use_line(p);
            done.push(card);
            b.gauge[0] -= 100;
        }
        assert_eq!(bars, [-706, -486, -334]);
        assert_eq!(b.gauge, [400, 1000]);
        // used lines are never dealt, and the next line needs a gauge of 100
        h.refill(&mut Rng(1));
        let mut dealt: Vec<i32> = h.slots.iter().flatten().map(|&p| h.deck[p]).collect();
        dealt.sort();
        assert_eq!(dealt, [0, 96]);
        assert_eq!(
            Hand::new(vec![97], true).next_line(&lines[0], 99, &[], line_of),
            None
        );
    }

    /// FUN_0004d818's record pick on a made-up table: the group base by chapter and battle (0 for the other
    /// battles), the id from the rounds won, and 6 when that id is missing.
    #[test]
    fn ai_record_pick() {
        let mut t = vec![0u8; 4 + 136 * 0x28];
        let mut set = |r: usize, id: i16, special: i16| {
            t[4 + r * 0x28..][..2].copy_from_slice(&id.to_le_bytes());
            t[4 + r * 0x28 + 6..][..2].copy_from_slice(&special.to_le_bytes());
        };
        set(0, 6, 10); // other battles: record 0
        set(0xC, 6, 20); // chapter 0
        set(0x10 + 2 * 0x14 + 5 + 1, 6, 30); // chapter 3, battle 1
        set(0x10 + 2 * 0x14 + 5 + 3, 4, 40); // its id 4: the CPU has won a round
        let special = |ch, bt, won| ai_record(&t, ch, bt, won).map(|a| a.special);
        assert_eq!(special(-1, 0, [0, 0]), Some(10));
        assert_eq!(special(0, 2, [0, 0]), Some(20));
        assert_eq!(special(3, 1, [0, 0]), Some(30));
        assert_eq!(special(3, 1, [1, 0]), Some(40));
        assert_eq!(special(3, 1, [1, 1]), Some(30)); // no id 5: falls back to 6
        assert_eq!(special(3, 2, [0, 0]), None);
    }

    /// A random draw deals every deck position once.
    #[test]
    fn random_draw_deals_each_card_once() {
        let (mut h, mut rng) = (Hand::new((0..30).collect(), true), Rng(0x1234_5678));
        let mut seen = vec![];
        h.refill(&mut rng);
        while !h.is_empty() {
            let slot = (0..3).find(|&i| h.slots[i].is_some()).unwrap();
            seen.push(h.play(slot).unwrap());
            h.refill(&mut rng);
        }
        seen.sort();
        assert_eq!(seen, (0..30).collect::<Vec<_>>());
    }

    /// Scripted picks come first; then a special, the first combo, or the best factor's lowest slot.
    #[test]
    fn auto_picks() {
        assert_eq!(
            parse_picks("1, c3,s"),
            [Choice::Card(0), Choice::Combo(2), Choice::Special]
        );
        let card = |factor| {
            Some(Card {
                line: 0,
                kind: 0,
                factor,
                strength: 0,
                text: String::new(),
                cut_in: false,
            })
        };
        // the choice's tone (FUN_0003f5e8): strength 300 or more 15, else the matchup's 2 / 19 / 1
        let tone = |factor, strength| card(factor).map(|c| Card { strength, ..c }.tone());
        assert_eq!(
            [
                tone(1.2, 299),
                tone(0.8, 100),
                tone(1.0, 0),
                tone(0.8, 300),
                tone(1.0, -300)
            ],
            [Some(2), Some(19), Some(1), Some(15), Some(15)]
        );
        assert_eq!(
            Auto(parse_picks("s")).choose(&[None, None, None], &[], true),
            Choice::Special
        );
        assert_eq!(
            Auto(Default::default()).choose(&[None, None, None], &[], false),
            Choice::Card(0)
        );
        let hand = [card(1.0), card(1.2), card(1.2)];
        let mut me = Auto(parse_picks("3"));
        assert_eq!(me.choose(&hand, &[], false), Choice::Card(2));
        assert_eq!(me.choose(&hand, &[], false), Choice::Card(1));
        assert_eq!(me.choose(&hand, &[2], false), Choice::Combo(2));
        assert_eq!(me.choose(&hand, &[2], true), Choice::Special);
        assert!(allowed(Choice::Card(0), &[None, None, None], &[], false));
        assert!(!allowed(Choice::Card(3), &[None, None, None], &[], false));
    }
}
