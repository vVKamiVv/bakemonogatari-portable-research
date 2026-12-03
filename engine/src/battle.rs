//! Battle rules (docs/battle-flow.md#the-rules): type matchups, the bar, the gauges and winning.
//! Pure state, no I/O. Specials, bonus rules and the tutorial's ±999 stop are not modelled.

use crate::formats::{i32_at, TalkLine};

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

/// A battle setup (0x128 bytes): the characters of side 0 and 1, the chapter, the other-battle index (-1 for a
/// story battle), the battle number and the tutorial flag.
pub struct Setup {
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

/// FUN_0004c988: the story deck of chapter `ch`, battle `bt` as (deck file, column), from the map at 0x176DEC.
pub fn story_deck(eboot: &[u8], ch: i32, bt: i32) -> Option<(u32, usize)> {
    let o = 0x176DEC + F + 8 * (ch * 4 + bt) as usize;
    let (file, col) = (i32_at(eboot, o), i32_at(eboot, o + 4));
    (0..7).contains(&file).then(|| (STORY_DECKS[file as usize], col as usize))
}

/// A deck table column: u32 30, then 30 rows of 20 s16; a value - 1 is a card (its line minus the system lines).
pub fn deck(table: &[u8], col: usize) -> Vec<i32> {
    (0..30)
        .map(|r| i16::from_le_bytes([table[4 + r * 40 + col * 2], table[5 + r * 40 + col * 2]]) as i32 - 1)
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
}
