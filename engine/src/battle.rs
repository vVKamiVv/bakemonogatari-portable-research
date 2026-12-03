//! Battle rules (docs/battle-flow.md#the-rules): type matchups, the bar, the gauges and winning.
//! Pure state, no I/O. Specials, bonus rules and the tutorial's ±999 stop are not modelled.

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
        let f = factor(line.kind, self.last[side ^ 1]);
        let pct = line.against[self.chr[side ^ 1]] as i32;
        let push = ((line.strength as i32 * pct / 100) as f32 * f) as i32;
        self.bar = (self.bar + if side == 0 { push } else { -push }).clamp(-END, END);
        self.gauge[side] = (self.gauge[side] + (line.power as f32 * f) as i32).clamp(0, FULL);
        self.last[side] = Some(line.kind);
        f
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
                let left: Vec<usize> = (0..self.deck.len()).filter(|&p| !self.dealt[p]).collect();
                (!left.is_empty()).then(|| left[rng.next() as usize % left.len()])
            } else {
                let p = (self.next..self.deck.len()).find(|&p| !self.dealt[p]);
                self.next = p.map_or(self.deck.len(), |p| p + 1);
                p
            };
            if let Some(p) = pos {
                self.dealt[p] = true;
            }
            self.slots[i] = pos;
        }
    }

    /// The card in a slot; the slot is left empty.
    pub fn play(&mut self, slot: usize) -> Option<i32> {
        self.slots[slot].take().map(|p| self.deck[p])
    }

    pub fn is_empty(&self) -> bool {
        self.slots.iter().all(Option::is_none)
    }

    /// FUN_000407b4, a story battle's CPU (player +0x5A4): the slot holding the earliest deck position, so the
    /// deck plays in order. Its combo branch (AI record +0x14) runs first in the game and is not modelled.
    pub fn oldest(&self) -> Option<usize> {
        (0..3)
            .filter(|&i| self.slots[i].is_some())
            .min_by_key(|&i| self.slots[i])
    }
}

/// A battle setup (0x128 bytes): the characters of side 0 and 1, the chapter, the other-battle index (-1 for a
/// story battle), the battle number and the tutorial flag.
pub struct Setup {
    /// word 0: 2 = a story battle
    pub mode: i32,
    pub chr: [usize; 2],
    pub chapter: i32,
    pub other: i32,
    pub battle: i32,
    pub tutorial: bool,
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
}
