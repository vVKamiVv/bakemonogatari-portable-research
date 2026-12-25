// SPDX-License-Identifier: MPL-2.0
//! The battle screen (docs/battle-screen.md): the bar, both gauges, the bar-tip icon and side 0's hand, as sprite
//! animations of the game's own HUD files at the frames the HUD widgets set. Side 0 is the player's side.
//! The name plates never show in the game (FUN_000698c0 hides them) and rock-paper-scissors belongs to free battles,
//! which the engine does not play.

use crate::battle;
use crate::battle::Input;

/// The bar strip and combo counter (ID13707), the gauges (ID13713), the hand cards (ID13711), the button prompts
/// (ID13659).
const BAR: u32 = 13707;
const PROMPT: u32 = 13659;
const GAUGES: u32 = 13713;
const CARDS: u32 = 13711;
/// The round titles (ID13709): anim 0 "×", 1–3 壹/貳/參試合目, 4 開始, 5 the letterbox.
const ROUND: u32 = 13709;
/// The round card (ID13733): the winner (anims 0 壹 and 1 貳 by side, 2 敵 for a CPU), 3 勝利, 6–8 壹/貳/參試合目.
const ROUND_CARD: u32 = 13733;
/// Not a file: where the subtitle (the playing line's text) is drawn among the sprites.
pub const SUBTITLE: u32 = 0;
/// Not a file: a hand card's text (anim 0 the front card's, 1 the old front card's during a turn), a column whose
/// centre line's top is at `at`; the item's frame is the text's opacity.
pub const CARD_TEXT: u32 = 1;
/// The bar-tip icon file by the player side's battle character (FUN_0006a3a0, HUD +0x64).
const ICONS: [u32; 12] = [
    13691, 13685, 13695, 13697, 13701, 13687, 13683, 13693, 13699, 0, 13689, 13703,
];

/// The bar (battle +0x44, −1000 to 1000) and both gauges (player +0x10, 0 to 1000).
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Meters {
    pub bar: i32,
    pub gauge: [i32; 2],
}

/// The meters as the screen shows them, one frame at a time. A changed bar waits 30 frames (FUN_00036830), then
/// the battle moves it there in 30 (FUN_00037114) and the bar widget follows it, a fifth of the way each frame
/// (FUN_0006f4e0, FUN_0006eef4). Each gauge moves at most 10 a frame (FUN_0007373c).
#[derive(Clone, Debug, Default)]
pub struct Shown {
    target: Meters,
    /// the battle's bar: frames until its move starts, frames left of it, where it started, how far it goes
    wait: i32,
    left: i32,
    start: i32,
    change: i32,
    bar: i32,
    /// the bar widget's blend from `from` to the battle's bar
    from: i32,
    blend: f32,
    /// what the screen shows
    pub meters: Meters,
    /// per gauge, the last value under 500 it showed: ring 1 keeps that frame above 500 (FUN_00073d4c)
    pub under: [i32; 2],
    /// the `es_s_btl` tones the battle screen played this frame (`tones()` takes them)
    tones: Vec<i32>,
    /// the scene's frames stepped, whether it starts a round, and its card's attacker and push
    frame: u32,
    round: bool,
    push: Option<(Banner, i32)>,
    /// the scene frame an interrupt cuts the scene on (`cut_at`)
    cut: Option<u32>,
    /// whether the move is a push of 300 or more, which shakes the bar until 9 updates after it (battle +100, the
    /// widget's +0x34: FUN_0003a2bc, FUN_00037114, FUN_0006eef4), and the updates it still shakes
    hard: bool,
    shaking: i32,
    fx: Fx,
}

/// What the battle screen's widgets play besides the meters, for `View`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fx {
    /// the bar-tip icon's state (`Icon`)
    pub icon: Icon,
    /// per gauge, the anim the shown value's last threshold started (6 / 8 at 250 and 500, 7 / 9 at 1000) and
    /// frames since (FUN_00073fd4)
    pub gauge: [Option<(usize, f32)>; 2],
    /// frames since 割込 (the prompt's anim 49) started
    pub cut: Option<f32>,
    /// side 1's last card type: its icon stays on its last frame until side 1's next card (FUN_00075f50) or the
    /// round's start (FUN_000743bc); test 91 saw it through side 0's next scenes
    pub held: Option<i16>,
    /// side 0's last card and the frames since: its icon and 属性 row play on through the scenes after its own
    pub card: Option<(Banner, f32)>,
    /// the last line of a combo that is over, and the frames since (`Shown::end_combo`)
    pub out: Option<(Banner, f32)>,
    /// per side, frames since its used-up mark (🚫) last started (gauge anim 14 the player's, 15 the other's,
    /// FUN_00073cc8): frames 0–5 once, then held (`Shown::mark`); negative while a round's title hides it
    pub used: [Option<f32>; 2],
    /// where the shaking bar and its icon stand off their place, in pixels (`Shown::shaking`)
    pub shake: [f32; 2],
    /// what the middle of side 0's ring shows at a full gauge
    pub middle: Middle,
}

/// The middle of side 0's full ring: the label until side 0 may choose (its mode 2 or 4), then the △ until it has
/// (FUN_00073c5c). Filling takes the label away and does not bring the △ (FUN_00073d4c; test 102).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Middle {
    #[default]
    Label,
    Empty,
    Special,
}

/// The bar-tip icon's widget (FUN_0006eccc; its state at +0x10): what it plays and frames since it started, and
/// frames since the player's gauge filled (anim 11 over the state's own, FUN_0006e754), if it has.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Icon {
    pub state: u8,
    pub t: f32,
    pub full: Option<f32>,
}

impl Icon {
    /// The HUD manager updates the gauges, this widget and then the bar (FUN_0006ae24). So a state the battle or a
    /// gauge sets is first drawn on its anims' frame 1, and the idle one the bar sets on frame 0 (test 102).
    fn set(&mut self, state: u8, t: f32) {
        *self = Icon {
            state,
            t,
            full: None,
        };
    }
}

impl Shown {
    /// The scene's meters; `jump` (a round's start) shows them at once. `banner` is the scene's card, whose push
    /// plays a tone when the bar starts moving.
    /// shortcut: a gauge's tone plays when the scene sets it; the game plays a landed press's +125 with the hit
    /// (test 53)
    pub fn set(&mut self, m: Meters, jump: bool, banner: Option<&Banner>) {
        if jump {
            // a round's set-up plays a shown used-up mark again as the HUD comes back (FUN_00043398 case 0xE ->
            // FUN_00035510): test 98 saw KYM's frames 1–5 on the start line's frames 2–6. The first view is one
            // step in
            let used = self.fx.used.map(|u| u.map(|_| -HUD_BACK));
            *self = Shown {
                target: m,
                bar: m.bar,
                blend: 1.0,
                meters: m,
                under: m.gauge.map(|g| g.min(499)),
                round: true,
                // tones stepped but not yet taken still play
                tones: std::mem::take(&mut self.tones),
                // the next round's start resets the icon (FUN_00043398 case 3 -> FUN_0006e478) and drops side 1's
                // held type icon (FUN_000743bc)
                ..Default::default()
            };
            // its first step() counts the idle anim to frame 0
            self.fx.icon.t = -1.0;
            self.fx.used = used;
        } else {
            if m.bar != self.target.bar {
                self.wait = 30;
                // only a new move replaces the push: a reply scene keeps the card's push waiting
                self.push = banner.map(|b| (*b, m.bar - self.target.bar));
            }
            self.gauges(m.gauge);
            // a cut belongs to the scene it was set with (cut_at follows set)
            (self.target, self.round, self.frame, self.cut) = (m, false, 0, None);
        }
        if let Some(b) = banner.filter(|b| b.side == 1 && (0..=2).contains(&b.kind)) {
            self.fx.held = Some(b.kind);
        }
        // side 0 may answer the CPU's card (mode 4, FUN_0003c654), though not yet in the engine
        if banner.is_some_and(|b| b.side == 1) {
            self.choosing(true);
        }
        if let Some(b) = banner.filter(|b| b.side == 0) {
            // its first step() counts to frame 0
            self.fx.card = Some((*b, -1.0));
        }
        // a missed combo's banner, which plays again, gives way to side 0's next card
        if banner.is_some_and(|b| b.combo > 0 || b.side == 0) {
            self.fx.out = None;
        }
        // FUN_0003c5dc: a combo line with a next line queued plays 23 as it starts, either side (test 55)
        if banner.is_some_and(|b| b.next.is_some()) {
            self.tones.push(23);
        }
    }

    /// The combo of the playing line `b` is over (FUN_0003cfcc, `battle::SETTLE` updates after its scene is
    /// finished): its count goes, the screen's border plays out, and a next card still waiting leaves (test 99).
    pub fn end_combo(&mut self, b: &Banner) {
        if b.combo > 0 && self.fx.out.is_none() {
            self.fx.out = Some((*b, 0.0));
        }
    }

    /// A special's start line or a counter line of `side` comes on the next update (`battle::marks_used`): its
    /// used-up mark plays from frame 0, again if it already showed (FUN_0003cdc0 at a special's step 0, FUN_0003ceac;
    /// seen live, test 97: a mark already on went back to frame 0 at TUB's counter and at her special after a lost
    /// race).
    pub fn mark(&mut self, side: usize) {
        self.fx.used[side] = Some(0.0);
    }

    /// A turn of `side` with no card (battle::NO_CARD_LINE) was just set: side 1's last type icon goes (FUN_00075f50;
    /// seen live, test 96). Side 0's held icons are already gone by then.
    pub fn no_card(&mut self, side: usize) {
        if side == 1 {
            self.fx.held = None;
            // side 0 may answer it as a card (mode 4)
            self.choosing(true);
        }
    }

    /// Side 0 may choose from now on (its mode 2 or 4: FUN_0003c538, FUN_0003c654), or no more (FUN_0003c4a8): a full
    /// gauge's △ comes, unless its special is used up, or goes.
    pub fn choosing(&mut self, on: bool) {
        if self.meters.gauge[0] < 1000 {
            return;
        }
        if !on {
            self.fx.middle = Middle::Label;
        } else if self.fx.used[0].is_none() {
            self.fx.middle = Middle::Special;
        }
    }

    /// `side`'s `line` comes next, before the step of the update before its frame 0: the icon burns (state 7) from
    /// side 0's special's start line (FUN_0003cdc0) until its missed press's line 4 (FUN_0003ceec; test 102).
    pub fn coming(&mut self, side: usize, line: usize) {
        if (side, line) == (0, battle::special_line(0, false)) {
            self.fx.icon.set(7, 0.0);
        } else if (side, line) == (0, 4) {
            self.special_over();
        } else if (side, line) == (1, 4) {
            // the CPU missed its special's press, which side 0 may answer (FUN_000394d4)
            self.choosing(true);
        }
    }

    /// The line `last` is over (`battle::SETTLE` updates after its scene is finished): a race that side 0 lost ends the
    /// burning face (FUN_0003d088).
    pub fn line_over(&mut self, last: (usize, usize)) {
        if last == (0, battle::race_line(true, false)) {
            self.special_over();
        }
    }

    /// The line `last` ended its turn (`battle::TURN` updates after its scene is finished, tests 96–102), and the round
    /// too if it has a loser: the icon then shows it won (4) or lost (5) until the next one (state 20, FUN_0003b210).
    /// `chr1` is side 1's character.
    pub fn turn_over(&mut self, last: (usize, usize), chr1: usize, loser: Option<usize>) {
        if let Some(loser) = loser {
            if !matches!(self.fx.icon.state, 4 | 5) {
                // once: the window calls this on every update until the next line, and the gauge may fill in between
                // (FUN_00039b7c -> FUN_0003c4a8)
                self.choosing(false);
                self.fx.icon.set(if loser == 1 { 4 } else { 5 }, 0.0);
            }
        } else if last == (1, battle::reply_line(chr1)) {
            // side 0's own turn ends only here after its choice's: its label comes back (FUN_0003c4a8)
            self.choosing(false);
        }
    }

    fn special_over(&mut self) {
        if self.fx.icon.state == 7 {
            self.fx.icon.set(0, 0.0);
        }
    }

    /// What the widgets play, for `View`.
    pub fn fx(&self) -> Fx {
        self.fx
    }

    /// The scene just set is cut by an interrupt on its frame `at`: 割込 shows 6 frames earlier, the CPU's choice
    /// (FUN_0003f5e8 sets choice 3 at S + 47; FUN_00038634 -> FUN_00069f00 -> FUN_00071fdc plays anim 49 over
    /// frames 0–35 and tone 0x1A), and the cut-in scene starts at S + 53 (read from the code).
    pub fn cut_at(&mut self, at: Option<u32>) {
        self.cut = at;
    }

    /// The gauges the shown ones move to.
    pub fn gauge(&self) -> [i32; 2] {
        self.target.gauge
    }

    /// New gauges (FUN_00073bb0): a target plays 20 when it rises, 21 when it falls.
    pub fn gauges(&mut self, gauge: [i32; 2]) {
        for (g, was) in gauge.into_iter().zip(self.target.gauge) {
            if g != was {
                self.tones.push(if g > was { 20 } else { 21 });
            }
        }
        self.target.gauge = gauge;
    }

    /// The tones played since the last call, in order.
    pub fn tones(&mut self) -> Vec<i32> {
        std::mem::take(&mut self.tones)
    }

    /// One frame on.
    pub fn step(&mut self) {
        let fx = &mut self.fx;
        fx.icon.t += 1.0;
        for f in [&mut fx.icon.full, &mut fx.cut].into_iter().flatten() {
            *f += 1.0;
        }
        for g in fx.gauge.iter_mut().flatten() {
            g.1 += 1.0;
        }
        for u in fx.used.iter_mut().flatten() {
            *u += 1.0;
        }
        for c in [&mut fx.card, &mut fx.out].into_iter().flatten() {
            c.1 += 1.0;
        }
        if self.cut.is_some_and(|c| self.frame + 6 == c) {
            self.tones.push(0x1A);
            // the battle sets it, so its first drawn frame is its frame 1 (test 99), as in `prompt_items`' race
            self.fx.cut = Some(1.0);
        }
        // FUN_00070e94: the round's title plays 28 on its second frame, 開始 on its third (its count 0x1C)
        if self.round && [1.0, 31.0].contains(&(self.frame as f32 - BEFORE_TITLE)) {
            self.tones.push(28);
        }
        self.frame += 1;
        if self.wait > 0 {
            self.wait -= 1;
            if self.wait == 0 {
                (self.start, self.change, self.left) = (self.bar, self.target.bar - self.bar, 30);
                // shortcut: a push cut short at the bar's end may miss the 300, as in `push_tones`
                self.hard = self.push.map_or(self.change, |p| p.1).abs() >= 300;
                if let Some((b, push)) = self.push.take() {
                    self.tones.extend(push_tones(push, b.side));
                    // FUN_0003a2bc at the push's start: for side 0 state 1, its combo 8, its cut-in 10; against it
                    // 2 under 300, else 3. A special's scenes carry no banner, so their push sets no state here
                    // shortcut: a CPU special's push (FUN_0003a7e0, 301) does not set state 3
                    let state = match push {
                        1.. if b.side == 0 && b.cut_in => 10,
                        1.. if b.side == 0 && b.combo > 0 => 8,
                        1.. => 1,
                        -299..=-1 => 2,
                        _ => 3,
                    };
                    if push != 0 && self.fx.icon.state != 7 {
                        self.fx.icon.set(state, 1.0);
                    }
                }
            }
        } else if self.left > 0 {
            self.left -= 1;
            let bar = self.start + self.change * ((30 - self.left) * 100 / 30) / 100;
            self.bar = bar.clamp(-1000, 1000);
            if self.hard {
                self.shaking = 10;
            }
            // the widget blends again from what it shows
            self.from = self.meters.bar;
            if self.meters.bar != self.bar {
                self.blend = 0.0;
            }
        }
        // each axis at random by −2 to 2 pixels, the same for the bar and its icon
        // shortcut: the numbers are the engine's own, not the game's shared generator's
        self.shaking = (self.shaking - 1).max(0);
        self.fx.shake = match self.shaking {
            0 => [0.0; 2],
            _ => [7919u32, 104_729]
                .map(|m| (self.frame.wrapping_add(1).wrapping_mul(m) >> 4) % 5)
                .map(|n| n as f32 - 2.0),
        };
        if self.blend < 1.0 {
            self.blend = (self.blend + 0.2).min(1.0);
            let b = self.bar as f32 * self.blend + self.from as f32 * (1.0 - self.blend);
            self.meters.bar = b as i32;
            // FUN_0006eef4 -> FUN_0006e5c0: the blend done, a push's state goes back to idle (not 4, 5 or 7)
            if self.blend >= 1.0 && matches!(self.fx.icon.state, 1..=3 | 8 | 10) {
                self.fx.icon.set(0, 0.0);
            }
        }
        for k in 0..2 {
            let g = &mut self.meters.gauge[k];
            let was = *g;
            *g += (self.target.gauge[k] - *g).clamp(-10, 10);
            // FUN_00073fd4, on the shown value rising: past 250 or 500 anim 6 (the other side's 8) plays once,
            // reaching full anim 7 (9) and tone 22, and the player's full gauge plays the icon's anim 11. Each is first
            // drawn on its frame 1 (test 102)
            if was < 1000 && *g >= 1000 {
                self.tones.push(22);
                self.fx.gauge[k] = Some((7 + 2 * k, 1.0));
                if k == 0 {
                    self.fx.icon.full = Some(1.0);
                    self.fx.middle = Middle::Empty;
                }
            } else if [250, 500].iter().any(|&l| was < l && *g >= l) {
                self.fx.gauge[k] = Some((6 + 2 * k, 1.0));
            }
            if *g < 500 {
                self.under[k] = *g;
            }
        }
    }
}

/// The tones of a card's bar push (FUN_0003a2bc), as side 0 (the player) hears it: for side 0 13 (under 300) or 14,
/// against it 17 (under 300) or 18; a CPU attacker's push of 300 or more adds 15. A push of 0 plays none.
/// shortcut: `push` is the bar's change, so a push cut short at the bar's end may pick 13 or 17 where the game's
/// full push picks 14 or 18
fn push_tones(push: i32, attacker: usize) -> Vec<i32> {
    let mut t = match push {
        0 => return vec![],
        1..=299 => vec![13],
        300.. => vec![14],
        -299..=-1 => vec![17],
        _ => vec![18],
    };
    if attacker == 1 && push.abs() >= 300 {
        t.push(15);
    }
    t
}

/// A card's matchup banner (FUN_00075f50): the attacker's side, its card's type, the type matchup (0 wins ×1.2,
/// 1 loses ×0.8, 2 draws) and the card's percent against the defender's character (line +0x28.., 100 = even).
/// `combo` is the play's count in a combo (player +0x434 + 1, FUN_0003ca84), 0 for a normal card; `next` the type and
/// talk line of the combo's next card, if one follows (its button sequence plays during this line).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Banner {
    pub side: usize,
    pub kind: i16,
    pub matchup: usize,
    pub pct: i16,
    pub combo: usize,
    pub next: Option<(i16, usize)>,
    /// a CPU's cut-in card (choice 3)
    pub cut_in: bool,
}

/// Side 0's button prompt (HUD +0x3C) during a scene: what it is asked to press, the frames of the buttons it
/// landed and the frame it missed, from the scene's start, and whether that miss came from the scene's end, not a
/// key.
#[derive(Clone, Debug, PartialEq)]
pub struct Prompt {
    pub input: Input,
    pub hits: Vec<f32>,
    pub miss: Option<f32>,
    pub late: bool,
    /// a race's wrong buttons
    pub wrong: Vec<f32>,
}

impl Prompt {
    pub fn new(input: Input) -> Prompt {
        Prompt {
            input,
            hits: vec![],
            miss: None,
            late: false,
            wrong: vec![],
        }
    }

    /// What the next scene's `input` shows on the update before it (test 99): a button sequence, on its frame 1.
    pub fn before(input: &Option<Input>) -> Option<Prompt> {
        input
            .clone()
            .filter(|i| matches!(i, Input::Sequence(_)))
            .map(Prompt::new)
    }

    /// As the engine's own side 0 plays it (battle::Auto lands everything): a press on its frame, a sequence's
    /// buttons 10 frames apart from frame 30, once its icons have faded in.
    pub fn landed(input: Input) -> Prompt {
        let mut p = Prompt::new(input);
        match p.input.clone() {
            Input::Press(press) => p.key(press.key(), press.frame as f32),
            Input::Sequence(b) => {
                (0..b.len()).for_each(|k| p.key(b[k] as i32, (30 + 10 * k) as f32))
            }
            Input::Race { prompts, .. } => {
                let intro = p.input.race_intro().unwrap();
                (0..12).for_each(|k| {
                    p.key(
                        prompts[k] as i32,
                        (intro + crate::battle::AUTO_RACE[k]) as f32,
                    )
                });
                p.over(p.input.race_end().unwrap() as f32);
            }
        }
        p
    }

    /// Whether it landed, once decided.
    pub fn result(&self) -> Option<bool> {
        let landed = match &self.input {
            Input::Press(_) => !self.hits.is_empty(),
            Input::Sequence(b) => self.hits.len() == b.len(),
            // decided by its 12th prompt, or when it stops (FUN_00039854)
            Input::Race { rival, .. } => {
                let intro = self.input.race_intro().unwrap() as f32;
                let made: Vec<u32> = self.hits.iter().map(|&h| (h - intro) as u32).collect();
                if made.len() == 12 || self.miss.is_some() {
                    return Some(crate::battle::race_won(&made, rival));
                }
                false
            }
        };
        if self.miss.is_some() {
            Some(false)
        } else {
            landed.then_some(true)
        }
    }

    /// Key `key` (△ ○ ✕ □ L R L+R as 0–6) pressed at frame t (FUN_00030efc). A sequence takes its buttons in
    /// order; a wrong one misses at once (FUN_00071e50). A wide window (連打, mash) lands on its first right press;
    /// each further one plays the hit again (state 2).
    /// shortcut: a lone L or R is ignored while L+R is asked, as keys are not pressed on the same frame; mashing is
    /// taken until the window closes, while the game's state 2 has no window check and lasts to the scene's end
    /// (FUN_00030efc; test 73), a few frames longer
    pub fn key(&mut self, key: i32, t: f32) {
        if let (Input::Press(p), Some(true)) = (&self.input, self.result())
            && p.wide()
            && key == p.key()
            && (t as i32) < p.end()
        {
            self.hits.push(t);
        }
        if self.result().is_some() {
            return;
        }
        // a race takes its prompts in order once the widget's start is over (FUN_00031438 waits in its state 1);
        // a wrong face button only plays 0x19, L and R are not read
        if let Input::Race { prompts, .. } = &self.input {
            if t < self.input.race_intro().unwrap() as f32 {
                return;
            }
            let end = self.input.race_end().unwrap() as f32;
            if t >= end {
                self.over(end);
            } else if prompts[self.hits.len()] as i32 == key {
                self.hits.push(t);
            } else if key < 4 {
                self.wrong.push(t);
            }
            return;
        }
        let hit = match &self.input {
            Input::Press(p) if p.key() == 6 && (4..6).contains(&key) => return,
            Input::Press(p) => match p.judge(key, t as i32) {
                Some(hit) => hit,
                None => return,
            },
            Input::Sequence(b) if key < 4 => b[self.hits.len()] as i32 == key,
            Input::Sequence(_) | Input::Race { .. } => return,
        };
        if hit {
            self.hits.push(t);
        } else {
            self.miss = Some(t);
        }
    }

    /// The scene is over at frame t: a press or sequence not made by then has missed.
    pub fn over(&mut self, t: f32) {
        if self.result().is_none() {
            (self.miss, self.late) = (Some(t), true);
        }
    }

    /// When a timed press's scene ends, from its start: 2 frames after a key decided it, landed in a narrow window or
    /// missed (FUN_00030efc sets the widget's state 3, its next update marks it done, and FUN_000394d4 starts the
    /// next scene; test 73). A landed wide window mashes on to the scene's end and a press with no key waits for it:
    /// None then, and for other prompts.
    pub fn ends(&self) -> Option<f32> {
        let Input::Press(p) = &self.input else {
            return None;
        };
        let landed = self.hits.first().copied().filter(|_| !p.wide());
        landed.or(self.miss.filter(|_| !self.late)).map(|d| d + 2.0)
    }

    /// A race's frame of decision: its 12th press, or when it stopped. None for other prompts or a race still on.
    fn race_decided(&self) -> Option<f32> {
        matches!(self.input, Input::Race { .. }).then_some(())?;
        self.result()?;
        self.miss.or(self.hits.last().copied())
    }

    /// The next line's frame 0 after a decided race, from the scene's start: `RACE_RESULT` frames on the result has
    /// shown (FUN_000724b8) and state 0xE comes, and the line starts 1 update later (5 of 5 logged, tests 97 and 98).
    pub fn race_over(&self) -> Option<f32> {
        self.race_decided()
            .map(|d| d + crate::battle::RACE_RESULT as f32 + 1.0)
    }

    /// The `es_s_btl` tones it plays, with their frames, in order. A press: each hit 4 + its number (5–7), or 23 in
    /// the wide window, and a miss by key 8 (FUN_00072088). A sequence: each right button 24, a wrong one 25
    /// (FUN_00071e50), then with 成功 46 or 失敗 47, 15 frames after it was decided (FUN_000727ec). A miss at the
    /// scene's end plays no tone of its own: the game calls these only on a key. A race: 0x1F as its prompts show and
    /// at its frames 30 and 60, 0x20 at 90 (FUN_0007319c), each right press but the 12th 0x17 and each wrong one 0x19
    /// (FUN_00031438), and as it is decided 10 for a win or 11 for a loss (FUN_000724b8, given 1 for the winner by
    /// FUN_00039854).
    pub fn sounds(&self) -> Vec<(f32, i32)> {
        let (hit, miss, hits) = match &self.input {
            Input::Press(p) => (if p.wide() { 23 } else { 4 + p.n }, 8, self.hits.len()),
            Input::Sequence(_) => (24, 25, self.hits.len()),
            // FUN_00031438 returns on the 12th before its 0x17
            Input::Race { .. } => (23, 25, 11),
        };
        let mut s: Vec<_> = self.hits.iter().take(hits).map(|&h| (h, hit)).collect();
        s.extend(self.wrong.iter().map(|&w| (w, 0x19)));
        s.extend(self.miss.filter(|_| !self.late).map(|m| (m, miss)));
        if let (Input::Sequence(_), Some(r)) = (&self.input, self.result()) {
            let decided = self.miss.or(self.hits.last().copied()).unwrap();
            s.push((decided + 15.0, if r { 46 } else { 47 }));
        }
        if let Input::Race { .. } = &self.input {
            let (intro, decided) = (self.input.race_intro().unwrap() as f32, self.race_decided());
            for (f, id) in [(-1.0, 0x1F), (30.0, 0x1F), (60.0, 0x1F), (90.0, 0x20)] {
                if decided.is_none_or(|d| intro + f <= d) {
                    s.push((intro + f, id));
                }
            }
            if let (Some(d), Some(won)) = (decided, self.result()) {
                s.push((d, if won { 10 } else { 11 }));
            }
        }
        s.sort_by(|a, b| a.0.total_cmp(&b.0));
        s
    }
}

/// The time limit for side 0's choice, in updates: the hand's +0x54 starts at 150 (`FUN_000743bc`) and counts
/// down once an update from side 0's turn start (`FUN_0003c538` → `FUN_0007484c`, `FUN_000745ec`; the hand can
/// stand open before that with the count stopped, test 95); at 0 the battle plays the front card as ○ does
/// (`FUN_000748b8`, `FUN_0003f0b8`; read from the code, logged in test 95)
pub const TIME_LIMIT: f32 = 150.0;

/// Side 0's hand while it chooses (the hand widget's state 0xC and its turns, states 1 and 2).
#[derive(Clone, Copy, Debug)]
pub struct Hand {
    /// each slot's card type, `None` for an empty slot
    pub kinds: [Option<i16>; 3],
    /// the front card's slot
    pub front: usize,
    /// the last turn: the old front card's slot, whether the hand turned to the right (→), and frames since the key
    pub turn: Option<(usize, bool, f32)>,
    /// frames since side 0's turn started (the engine's hand opens then), for the time bar
    pub open: f32,
    /// each slot's mark (`mark`)
    pub marks: [Option<usize>; 3],
    /// frames since △ or an empty slot was taken: the hand leaves without a decide (`SHORT`)
    pub short: Option<f32>,
}

/// The updates the hand leaves in once △ or an empty slot is taken (FUN_00078278 event 4 with +0x40 = 3, FUN_000750b8; test 102).
pub const SHORT: f32 = 5.0;

/// The mark (CARDS anim) beside the front card (FUN_00079268): 連撃 for one that can start a combo, 割り込み for one
/// with a cut-in the gauge pays, 割り込み／連撃 for both. The game would alternate two of them by the hand's +0x64,
/// which it only ever sets to 0 (read).
pub fn mark(starts: bool, cut_in: bool) -> Option<usize> {
    match (starts, cut_in) {
        (true, false) => Some(31),
        (false, true) => Some(34),
        (true, true) => Some(40),
        _ => None,
    }
}

/// What the screen shows: the meters, side 0's battle character, side 0's hand while it chooses, and `t`, frames
/// since the HUD appeared (for its looping animations).
pub struct View {
    pub meters: Meters,
    /// per gauge, the last value under 500 shown (`Shown::under`)
    pub under: [i32; 2],
    pub chr: usize,
    pub hand: Option<Hand>,
    /// whether a line's text is shown
    pub subtitle: bool,
    /// the round (0-based) and frames since it started
    pub round: Option<(usize, f32)>,
    /// at a round's end, the round (0-based), its winner, and frames since the loser's line started
    pub ended: Option<(usize, usize, f32)>,
    /// the playing card's banner and frames since the card
    pub banner: Option<(Banner, f32)>,
    /// side 0's button prompt and frames since its scene started
    pub prompt: Option<(Prompt, f32)>,
    /// the last scene's prompt, and frames since that scene started: its hit (16–20) and 成功 / 失敗 (47 / 48)
    /// play on over the next scene, as the prompt widget is the battle screen's, not the scene's
    pub carried: Option<(Prompt, f32)>,
    /// what the widgets play besides the meters (`Shown::fx`)
    pub fx: Fx,
    pub t: f32,
}

/// One sprite: file (`.ama` ID; its `.amt` is the next ID), animation, frame, and a screen offset. For
/// `CARD_TEXT` the animation picks the text (0 the front card's, 1 the old front card's) and the frame is its opacity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item {
    pub file: u32,
    pub anim: usize,
    pub frame: f32,
    pub at: [f32; 2],
}

fn item(file: u32, anim: usize, frame: f32) -> Item {
    Item {
        file,
        anim,
        frame,
        at: [0.0; 2],
    }
}

/// The characters a horizontal text draws as a run of their own (FUN_000226bc with +0x74 = 0).
const OWN_RUN: &str = "（）！：目・中当内口自囘日～｜＋－×÷＝＜＞￥＄％＃＆＊§Ω印円凹画回巨区向甲山旨申占叩同肉白匹冒由呂■";

/// The scene frame a subtitle page first shows on: the game draws it once the font has drawn each of its runs
/// (FUN_00021628 waits on FUN_00021ee8); a row splits into runs at `OWN_RUN`'s characters (FUN_000229d8).
/// shortcut: the font's pace is a fit, not read: 0.23 frames a character and 0.55 a run give the frames logged for
/// lines of 12 to 47 characters in 1 to 9 runs (3 to 15, tests 94 and 99); a round's first card once took 20
pub fn subtitle_shows(page: &str) -> f32 {
    let (mut chars, mut runs) = (0, 0);
    for row in page.split('\n') {
        chars += row.chars().count();
        runs += row
            .split(|c| OWN_RUN.contains(c))
            .filter(|r| !r.is_empty())
            .count();
        runs += row.chars().filter(|&c| OWN_RUN.contains(c)).count();
    }
    (0.23 * chars as f32 + 0.55 * runs as f32).floor().max(2.0)
}

/// The round's title and 開始 (FUN_000710c0), 30 frames each by its counts, play before the round's start line, which
/// then starts from its frame 0. Seen live (test 96, round 3; test 98, round 2): the title is drawn on 29 updates
/// and 開始 on 31.
const TITLE: f32 = 60.0;
const BEGIN: f32 = 29.0;

/// Updates before a round's title. A round's end empties the scene slots (FUN_000354d8), so the stage's clear colour
/// shows alone on 2 updates before a later round's title and on 1 between 開始 and the start line (seen live, tests 96
/// and 98). From the title on, round 1 is the same (seen live, test 102).
/// shortcut: 2 before round 1's title too; the game shows white there (test 102), for how long was not logged
const BEFORE_TITLE: f32 = 2.0;

/// Updates from a round's start to its start line's frame 0.
pub const LEAD: f32 = BEFORE_TITLE + TITLE + 1.0;

/// Whether update `t` of a round's start shows the stage's clear colour alone (`BEFORE_TITLE`).
pub fn flat(t: f32) -> bool {
    t < BEFORE_TITLE || (BEFORE_TITLE + TITLE..LEAD).contains(&t)
}

/// The update of a round's start the battle screen shows on again: hidden from the title on (FUN_00043398 step 3 ->
/// FUN_000698c0), it comes back on the start line's frame 2 (step 0xE, FUN_00069790; tests 98 and 102).
const HUD_BACK: f32 = LEAD + 2.0;

/// A round's end (FUN_00044614), in frames of the loser's line: its timer of 90 starts one update before frame 0.
/// At 40 (state 3) the battle screen hides (FUN_000698c0) and the round card shows at once (FUN_0006a094). The line
/// and the timer over, the card goes 2 updates later (states 7 and 0xB), as nothing was recorded for the replay
/// offer of state 4 (the engine records none). The card's start was seen live on frame 49 (test 98); its end there
/// came after the offer, so it is read from the code.
/// shortcut: after a line longer than this the round ends 2 updates after the line is finished; the game waits about
/// 4 more (read)
pub const ROUND_END: f32 = 91.0;
const CARD_SHOWS: f32 = 49.0;

/// The subtitle's page `frames` into its line (FUN_00022320 splits, FUN_000214b0 turns the pages): the text splits
/// at every second line break into at most 3 pages (the rest is dropped); each page but the last shows until the
/// page counter passes `time` (line +0x0A, 12 when 0 or less). The counter runs 2 ahead of the line's scene frame
/// (test 92). Nothing shows before the first page is ready (`subtitle_shows`).
pub fn subtitle_page(text: &str, frames: f32, time: i16) -> &str {
    let (mut pages, mut start, mut breaks) = (vec![], 0, 0);
    for (i, c) in text.char_indices() {
        if c == '\n' {
            breaks += 1;
            if breaks == 2 {
                pages.push(&text[start..i]);
                (start, breaks) = (i + 1, 0);
                if pages.len() == 3 {
                    break;
                }
            }
        }
    }
    if pages.len() < 3 && start < text.len() {
        pages.push(&text[start..]);
    }
    if pages.first().is_none_or(|p| frames < subtitle_shows(p)) {
        return "";
    }
    let time = if time <= 0 { 12.0 } else { time as f32 };
    let page = ((frames + 2.0) / (time + 1.0)) as usize;
    pages
        .get(page.min(pages.len().saturating_sub(1)))
        .copied()
        .unwrap_or("")
}

/// A loop over frames s..e−1 (FUN_0006bb64), `t` frames in.
fn looped(t: f32, s: f32, e: f32) -> f32 {
    s + t.rem_euclid(e - s).floor()
}

/// A hand card's text as the game sets it (FUN_00074740 sets obj +0x450, so FUN_00022320): its line breaks dropped,
/// one column, and from 14 characters the first 13 and "…".
/// shortcut: the `<…>` tags FUN_00022320 also drops when obj +0x3B4 is set are kept; none is known in a card's text
pub fn card_column(card: &str) -> String {
    let chars: Vec<char> = card.chars().filter(|&c| c != '\n').collect();
    if chars.len() >= 14 {
        chars[..13].iter().chain(['…'].iter()).collect()
    } else {
        chars.into_iter().collect()
    }
}

/// The bar-tip icon's anims and frames in its state (FUN_0006eccc's states, each starting its anims at frame 0):
/// idle 1; for side 0 2 with 6 once (state 1), 14 (8, a combo) or 13 (10, a cut-in); against it 3 with 7 once
/// (2), and 8 once (3, a push of 300 or more); a won round 4 with 9 (4), a lost one 5 with 10 (5); a special 2 with
/// 12 (7). A full gauge hides 6–14 and plays 11 once over frames 0–20 (FUN_0006e754, FUN_0006e3a4).
/// `FUN_0006bb64` loops frames s..e−1; `FUN_0006ba64` plays s..e−1 once and holds e.
pub fn icon_anims(i: &Icon) -> Vec<(usize, f32)> {
    // -1 until the first step after a state set outside step()
    let t = i.t.max(0.0);
    let once = |e: f32| t.min(e);
    let mut out = match i.state {
        1 => vec![(2, looped(t, 0.0, 10.0)), (6, once(8.0))],
        8 => vec![(2, looped(t, 0.0, 10.0)), (14, looped(t, 0.0, 25.0))],
        10 => vec![(2, looped(t, 0.0, 10.0)), (13, looped(t, 0.0, 25.0))],
        2 => vec![(3, looped(t, 0.0, 9.0)), (7, once(10.0))],
        3 => vec![(3, looped(t, 0.0, 9.0)), (7, once(10.0)), (8, once(15.0))],
        4 => vec![(4, looped(t, 0.0, 15.0)), (9, looped(t, 0.0, 30.0))],
        5 => vec![(5, looped(t, 0.0, 30.0)), (10, looped(t, 0.0, 52.0))],
        7 => vec![(2, looped(t, 0.0, 10.0)), (12, looped(t, 0.0, 25.0))],
        _ => vec![(1, looped(t, 0.0, 15.0))],
    };
    if let Some(f) = i.full {
        out.retain(|&(a, _)| a < 6);
        if f <= 20.0 {
            out.push((11, f));
        }
    }
    out
}

/// Updates before a card's frame 0 its first parts show on, over the last scene: the hand's decide on side 0's chosen
/// card, else the icon, the row and the count (test 99). A cut-in's come with its scene: the overlay before it hides
/// the battle screen.
pub fn lead_in(b: &Banner) -> u32 {
    match b.side {
        _ if b.cut_in => 0,
        0 if b.combo <= 1 => 4,
        _ => 1,
    }
}

/// The files `items` asks `anchor` about.
pub fn anchors(v: &View) -> Vec<u32> {
    let card = v.banner.is_some_and(|(b, _)| b.side == 0) || v.fx.out.is_some();
    let cards = if v.hand.is_some() || card { CARDS } else { 0 };
    let race = v
        .prompt
        .as_ref()
        .is_some_and(|(p, _)| p.input.race_intro().is_some());
    [ICONS[v.chr], cards, if race { PROMPT } else { 0 }]
        .into_iter()
        .filter(|&i| i != 0)
        .collect()
}

/// The screen's sprites in drawing order (the HUD manager's draw list, FUN_0006a7d4: gauges, bar, cards, icon).
/// `anchor` gives the position at a frame of an animation's root, or of its node with a segment id (the bar-tip
/// icon sits on its anim 0's root, the card text on the front card's node).
pub fn items(v: &View, anchor: impl Fn(u32, usize, f32, Option<u32>) -> [f32; 2]) -> Vec<Item> {
    let mut out = vec![];
    // the round card alone (FUN_0007168c), its anims playing from frame 0: frame 1 on its first update (test 98)
    // shortcut: a side 1 played by hand would show 貳 (anim 1); the engine's side 1 is always a CPU
    if let Some((round, winner, t)) = v.ended.filter(|e| e.2 >= CARD_SHOWS) {
        for anim in [2 * winner, 3, 6 + round.min(2)] {
            out.push(item(ROUND_CARD, anim, t.floor() - CARD_SHOWS + 1.0));
        }
        return out;
    }
    if let Some((round, t)) = v.round.filter(|r| r.1 < HUD_BACK) {
        // FUN_000710c0 (story battles): the round's title, then 開始 from `BEGIN`, over the letterbox; shown,
        // not played, so each stays on frame 0 (FUN_00070e94). A free battle opens with "×" first (not reachable here)
        let t = t - BEFORE_TITLE;
        if (0.0..TITLE).contains(&t) {
            let anim = if t < BEGIN { round.min(2) + 1 } else { 4 };
            out.push(item(ROUND, anim, 0.0));
            out.push(item(ROUND, 5, 0.0));
        }
        return out;
    }
    // FUN_00073d4c: a ring per half; at 1000 the full glow loops, and in side 0's middle the label or the △ glow
    // (`Middle`). Both loops start as the gauge fills
    for (side, &g) in v.meters.gauge.iter().enumerate() {
        let base = 3 * side;
        let full = v.fx.gauge[side].map_or(v.t, |g| g.1);
        match g {
            ..500 => out.push(item(GAUGES, base, (g.max(0) * 180 / 500) as f32)),
            500..1000 => {
                let u = v.under[side].clamp(0, 499);
                out.push(item(GAUGES, base, (u * 180 / 500) as f32));
                let f = ((g * 180 - 90000) / 500) as f32 + 1.0;
                out.push(item(GAUGES, base + 1, f.min(180.0)));
            }
            _ => out.push(item(GAUGES, base + 2, looped(full, 20.0, 109.0))),
        }
        // FUN_00073fd4's threshold anims, once over their length (6 / 8: 17 frames, 7 / 9: 21), where the file puts
        // them; hidden on the update after their end
        if let Some((anim, t)) = v.fx.gauge[side] {
            let len = if anim % 2 == 0 { 17.0 } else { 21.0 };
            if t < len {
                out.push(item(GAUGES, anim, t));
            }
        }
        // labels: anim 10 the player's (frame 0 壹), anim 11 the other's (frame 2 敵, a CPU)
        match (side, v.fx.middle) {
            (0, Middle::Special) if g >= 1000 => {
                out.push(item(GAUGES, 12, looped(full, 0.0, 10.0)))
            }
            (0, Middle::Empty) if g >= 1000 => {}
            (0, _) => out.push(item(GAUGES, 10, 0.0)),
            _ => out.push(item(GAUGES, 11, 2.0)),
        }
        // the used-up mark (🚫) over the label: frames 0–5 once, then held
        if let Some(t) = v.fx.used[side].filter(|&t| t >= 0.0) {
            out.push(item(GAUGES, 14 + side, t.min(5.0)));
        }
    }
    // FUN_0006f2e4: the strip (anim 0) and its fill (anim 1), frame (v + 1000) * 200 / 2000
    let bar = ((v.meters.bar.clamp(-1000, 1000) + 1000) / 10) as f32;
    for (anim, frame) in [(0, 0.0), (1, bar)] {
        out.push(Item {
            at: v.fx.shake,
            ..item(BAR, anim, frame)
        });
    }
    // FUN_0006f438 / FUN_0006f574, at each play of a combo: 連 (anim 4) and the count, played over frames 0–19 and
    // held: the ones digit 壹..玖 (anims 16–24) or, at exactly 10, a red 拾 (anim 5); a white 拾 (anim 25) from 11;
    // small digits below (anim 14 the ones, anim 15 the tens, held frames). The other side's sit 300 to the right.
    // The screen's border glow (anim 2, never moved) fades in over 0–9 from each play (FUN_0006f39c; FUN_0006ba64
    // restarts it at 0 through FUN_0002b568), then pulses over 10–19 in a loop (FUN_0006eef4). The battle starts all
    // of it on the update before the scene, on frame 1, so it is on 2 at the scene's frame 0 (test 99). Once the combo
    // is over the count goes and the border plays out over 20–29 (FUN_0006f3f0), again from its second frame.
    // shortcut: counts past 19 are not drawn
    let ended = |t: f32| t >= 0.0 && v.fx.out.is_some();
    if let Some((_, x)) = v.fx.out.filter(|o| o.1 < 10.0) {
        out.push(item(BAR, 2, 20.0 + x));
    }
    if let Some((b, t)) = v
        .banner
        .filter(|&(b, t)| (1..20).contains(&b.combo) && t >= -1.0 && !ended(t))
    {
        let t = t + 2.0;
        let glow = if t < 10.0 {
            t
        } else {
            looped(t - 10.0, 10.0, 20.0)
        };
        out.push(item(BAR, 2, glow));
        let at = [if b.side == 0 { 0.0 } else { 300.0 }, 0.0];
        let (ones, f) = (b.combo % 10, t.min(19.0));
        let mut push = |anim, frame| {
            out.push(Item {
                at,
                ..item(BAR, anim, frame)
            })
        };
        push(4, 0.0);
        push(if b.combo == 10 { 5 } else { 15 + ones }, f);
        if b.combo > 10 {
            push(25, f);
        }
        // the game sets anim 14 to frame 10 for a 0; its last key (frame 9) is the 0
        push(14, if ones == 0 { 9.0 } else { (ones - 1) as f32 });
        if b.combo >= 10 {
            push(15, 0.0);
        }
    }
    if v.subtitle {
        out.push(item(SUBTITLE, 0, 0.0));
    }
    // the hand while choosing: the stack (anim 0's idle loop 10..19), the cursor (anim 1), the arrows (anims 6 and
    // 7, held on frame 0) and the time bar (anim 2) on anim 1's node 6 (FUN_0007597c), the front card's type icon,
    // and the texts. A card text item's anim is 0 for the front card's text, 1 for the old front card's during a
    // turn; its frame is its opacity.
    // ← and → (events 2 and 1 in state 0xC, FUN_00078278) turn the hand for 4 updates (states 1 and 2): anim 0
    // plays 41–44 or 31–34, moving every card's node one place back or forward, and that side's arrow plays from
    // frame 10 (10–13 show) until the turn's end puts it back on 0 (FUN_0007597c). The old front card's icon fades
    // out (its frames 20–25, FUN_00079728), and the texts cross-fade: the new front card's, on node 4 or 2, comes in
    // by 32 / 255 an update while the old one's, on node 3, goes
    // (+0x48, FUN_0007577c, FUN_00075444, FUN_00079134). Then the hand idles again, its loop restarted on frame 10
    // (FUN_00074c54, FUN_00074d9c), and the new front card's icon fades in (frames 0–5, FUN_00079554). Logged once
    // per update (test 95).
    if let Some(h) = v.hand {
        let turn = h.turn.map(|(old, right, t)| (old, right, t.floor()));
        let turning = turn.filter(|&(_, _, u)| u < 4.0);
        let short = h.short.map(f32::floor);
        let f = match turn {
            // FUN_00078278 event 4 without a card: frames 20–25, the cards leaving to the left
            _ if short.is_some() => 20.0 + short.unwrap_or(0.0),
            Some((_, right, u)) if u < 4.0 => (if right { 31.0 } else { 41.0 }) + u,
            Some((_, _, u)) => looped(u - 4.0, 10.0, 20.0),
            None => looped(v.t, 10.0, 20.0),
        };
        out.push(item(CARDS, 0, f));
        // △ hides the front card's frame at once, the time bar, □ and the arrows an update later (test 102)
        if short.is_none() {
            out.push(item(CARDS, 1, 10.0));
        }
        let controls = short.is_none_or(|u| u < 1.0);
        // FUN_00075b00: the bar shows frame 100 − left × 100 / 150 (integer division), left being the updates left;
        // it grows up the card's frame as the time runs. It lies under the arrows, as in the game's frames (test 95)
        let at = anchor(CARDS, 1, 10.0, Some(6));
        let left = (TIME_LIMIT - h.open.floor()).max(0.0);
        if controls {
            out.push(Item {
                at,
                ..item(CARDS, 2, 100.0 - (left * 100.0 / TIME_LIMIT).floor())
            });
            // FUN_00075c38: a □ at the frame's corner when the front card has a mark
            if h.marks[h.front].is_some() {
                out.push(Item {
                    at,
                    ..item(CARDS, 5, 0.0)
                });
            }
        }
        for (anim, right) in [(6, false), (7, true)].into_iter().filter(|_| controls) {
            let fa = match turning {
                Some((_, r, u)) if r == right => 10.0 + u,
                _ => 0.0,
            };
            out.push(Item {
                at,
                ..item(CARDS, anim, fa)
            });
        }
        let (slot, frame) = match turn {
            Some((old, _, u)) if u < 4.0 => (old, 20.0 + u),
            Some((_, _, u)) if u < 9.0 => (h.front, u - 4.0),
            _ => (h.front, 10.0),
        };
        let frame = short.map_or(frame, |u| 20.0 + u);
        if let Some(k @ 0..=2) = h.kinds[slot] {
            out.push(item(CARDS, 10 + 6 * k as usize, frame));
        }
        // the mark goes with the icon: in over 0–10, a loop of 10–18, out over 21–24 (FUN_00079aa8, FUN_00079268,
        // FUN_00079d4c)
        if let Some(anim) = h.marks[slot] {
            let frame = match (short, turn) {
                (Some(u), _) => (21.0 + u).min(24.0),
                (_, Some((_, _, u))) if u < 4.0 => 21.0 + u,
                (_, Some((_, _, u))) if u < 14.0 => u - 4.0,
                (_, Some((_, _, u))) => looped(u - 14.0, 10.0, 19.0),
                _ => looped(v.t, 10.0, 19.0),
            };
            out.push(item(CARDS, anim, frame));
        }
        // FUN_00075444: a text is top-aligned and centred 100 above its node of anim 0
        let text = |which: usize, node: u32, opacity: f32| {
            let [x, y] = anchor(CARDS, 0, f, Some(node));
            Item {
                at: [x, y - 100.0],
                ..item(CARD_TEXT, which, opacity)
            }
        };
        match turning {
            Some((_, right, u)) => {
                let a = ((u + 1.0) * 32.0).min(255.0) / 255.0;
                out.push(text(0, if right { 2 } else { 4 }, a));
                out.push(text(1, 3, 1.0 - a));
            }
            // FUN_00079134: node 1 as the hand leaves
            None => out.push(text(0, if short.is_some() { 1 } else { 3 }, 1.0)),
        }
    }
    // FUN_00075f50: the matchup banner, each part played once from the card, then hidden on the update after its last
    // frame, but side 1's icon, which holds it (tests 94 and 99). Side 1's parts start on the update before the scene,
    // so they are on frame 2 at its frame 0 (test 99). Side 1's: the type icon (anim 14 + 6 × type, frames 0–48),
    // 属性 (54) with ○ / ✕ / △ (55–57) and 相性 (58) with above / below 100 (59 / 60), frames 0–54; at exactly 100
    // 相性 is hidden. Side 0's are the same parts on the left: icon 13 + 6 × type and anims 46–52
    // (FUN_0007689c / FUN_00077b08).
    // Side 0's icon flies in from the hand over its frames 0–9 (FUN_000751b8) and plays on over 10–64, which
    // starts the other parts: the fly-in on scene frame 27 and 属性 on 37, logged once per update (test 94).
    // A combo's later lines have no decide: event 6 (FUN_00078958) starts the fly-in on the update before the scene,
    // so everything comes 28 frames sooner (test 99).
    const SIDE0_FLY: f32 = 27.0;
    let fly = |b: &Banner, t: f32| t - if b.combo > 1 { -1.0 } else { SIDE0_FLY };
    // What waits: once side 0 chooses a card (FUN_00078278, event 4) the hand plays its decide, anim 0 frames
    // 120–150, with the 決 emblem (anim 62) on the chosen card's node (FUN_00079134), and keeps the front card, its
    // text and type icon. The card's scene starts 4 frames in, so the decide ends on scene frame 26 (FUN_000750b8)
    // and FUN_000751b8 then closes the hand (anim 0 frames 241–255) as the icon flies in (test 94, every update
    // logged). The game then holds the close's end frame, 255; by frame 254 the cards are off screen at alpha 0.04
    // (drawn from ID13711).
    // shortcut: the engine stops drawing the hand from scene frame 40 instead of holding frame 255
    // A combo's starter plays the same (test 99).
    // shortcut: a cut-in's decide is not drawn so, as side 0 has none; △ and an empty slot leave by `Hand::short`
    if let Some((b, t)) = v
        .banner
        .filter(|(b, _)| b.side == 0 && b.combo <= 1 && !b.cut_in)
    {
        let f = if t < SIDE0_FLY {
            (124.0 + t).min(150.0)
        } else {
            241.0 + t - SIDE0_FLY
        };
        if f < 254.0 {
            out.push(item(CARDS, 0, f));
            if t < SIDE0_FLY
                && let Ok(k @ 0..=2) = usize::try_from(b.kind)
            {
                out.push(item(CARDS, 10 + 6 * k, 10.0));
            }
            // on frames 120–150 node 3 moves to x 148 and is hidden; node 1 is the card shown, at (28, 154), where
            // the idle hand's node 3 stands and where the game draws the text and the emblem (drawn from ID13711;
            // test 94's frames)
            let node = if t < SIDE0_FLY { 1 } else { 3 };
            let [x, y] = anchor(CARDS, 0, f, Some(node));
            out.push(Item {
                at: [x, y - 100.0],
                ..item(CARD_TEXT, 0, 1.0)
            });
            if t + 4.0 < 21.0 {
                out.push(Item {
                    at: [x, y],
                    ..item(CARDS, 62, t + 4.0)
                });
            }
        }
    }
    // A combo's cards wait at the hand's place, in their own frame (anim 9, the text on its node 0x21,
    // FUN_0007569c) with their type icon (15 + 6 × type). The next one comes in over frames 0–5 with event 5
    // (FUN_00077b08, FUN_00076e34): on scene frame 28 of the starter, or on 4 of a later line, once the played
    // one's frame is out (20–25, from the update before the scene). Then the frame loops 5–20 and the icon holds.
    // After a missed sequence it stays to the scene's end, then leaves with its icon over 20–25 before the next turn
    // (event 6 with +0x74 = 0, test 99).
    let mut combo_card = |which: usize, frame: f32, icon: Option<(i16, f32)>| {
        out.push(item(CARDS, 9, frame));
        if let Some((k @ 0..=2, f)) = icon {
            out.push(item(CARDS, 15 + 6 * k as usize, f));
        }
        let [x, y] = anchor(CARDS, 9, frame, Some(0x21));
        out.push(Item {
            at: [x, y - 100.0],
            ..item(CARD_TEXT, which, 1.0)
        });
    };
    if let Some((b, x)) = v.fx.out.filter(|(b, x)| b.side == 0 && *x < 6.0)
        && let Some((kind, _)) = b.next
    {
        combo_card(1, 20.0 + x, Some((kind, 20.0 + x)));
    }
    if let Some((b, t)) = v
        .banner
        .filter(|&(b, t)| b.side == 0 && b.combo > 0 && !ended(t))
    {
        if b.combo > 1 && t < 4.0 {
            combo_card(0, 21.0 + t, None);
        }
        let shown = t - if b.combo > 1 { 4.0 } else { 28.0 };
        if let Some((kind, _)) = b.next.filter(|_| shown >= 0.0) {
            let frame = if shown < 5.0 {
                shown
            } else {
                looped(shown - 5.0, 5.0, 20.0)
            };
            combo_card(1, frame, Some((kind, shown.min(5.0))));
        }
    }
    let banner = v.banner.map(|(b, t)| match b.side {
        0 => (b, fly(&b, t)),
        _ => (b, t + 2.0),
    });
    // side 0's last card plays on beside side 1's (test 99) and through the scenes without one
    // after a missed sequence the starter's parts all play once more, 属性 from frame 0 as its next card has left
    // (FUN_00078958 event 6 with nothing queued, FUN_0007759c; seen live, test 102)
    let again =
        v.fx.out
            .filter(|(b, x)| b.side == 0 && b.next.is_some() && *x >= 7.0)
            .map(|(b, x)| (b, x + 3.0));
    let last = (v
        .fx
        .card
        .filter(|_| !v.banner.is_some_and(|(b, _)| b.side == 0)))
    .map(|(b, t)| (b, fly(&b, t)));
    let (last, banner) = match again {
        Some(_) => (again, banner.filter(|(b, _)| b.side == 1)),
        None => (last, banner),
    };
    for (b, t) in [last, banner].into_iter().flatten().filter(|c| c.1 >= 0.0) {
        // FUN_0006ba64's end frame is exclusive
        let (icon, end, f, base) = if b.side == 0 {
            (13, 64.0, t - 10.0, 46)
        } else {
            (14, 48.0, t, 54)
        };
        if let Ok(k @ 0..=2) = usize::try_from(b.kind)
            && (b.side == 1 || t < end + 1.0)
        {
            out.push(item(CARDS, icon + 6 * k, t.min(end)));
        }
        if (0.0..55.0).contains(&f) {
            out.push(item(CARDS, base, f));
            out.push(item(CARDS, base + 1 + b.matchup.min(2), f));
            if b.pct != 100 {
                out.push(item(CARDS, base + 4, f));
                out.push(item(CARDS, base + if b.pct > 100 { 5 } else { 6 }, f));
            }
        }
    }
    // side 1's last icon, held on its last frame through the scenes that are not its own card's
    if let Ok(k @ 0..=2) = usize::try_from(v.fx.held.unwrap_or(-1))
        && !v.banner.is_some_and(|(b, _)| b.side == 1)
    {
        out.push(item(CARDS, 14 + 6 * k, 48.0));
    }
    // the bar-tip icon: anims 1.. drawn at anim 0's node, which the bar's frame moves (FUN_0006eccc)
    let icon = ICONS[v.chr];
    if icon != 0 {
        let [x, y] = anchor(icon, 0, bar, None);
        let at = [x + v.fx.shake[0], y + v.fx.shake[1]];
        for (anim, frame) in icon_anims(&v.fx.icon) {
            out.push(Item {
                at,
                ..item(icon, anim, frame)
            });
        }
    }
    if let Some((p, t)) = &v.prompt {
        let mut items = prompt_items(p, *t);
        items.extend(race_markers(p, *t, &items, &anchor));
        // the widget draws its anims in order
        items.sort_by_key(|i| i.anim);
        out.extend(items);
    }
    // 割込: anim 49, once over frames 0–35 where the file puts it, across the cut into the cut-in card's scene
    if let Some(t) = v.fx.cut.filter(|&t| t < 36.0) {
        out.push(item(PROMPT, 49, t));
    }
    if let Some((p, t)) = &v.carried {
        let mut carried = prompt_items(p, *t);
        carried.retain(|i| matches!(i.anim, 16..=20 | 47 | 48));
        carried.sort_by_key(|i| i.anim);
        out.extend(carried);
    }
    out
}

/// The prompt widget's anims (ID13659) `t` frames into its scene.
///
/// A timed press (mode 2, FUN_000729bc): the button (anims 4–10 for △ ○ ✕ □ L R L+R) and its backing (11 face,
/// 12 L or R, 13 L+R) from 39 frames before the press is due (FUN_00072ea4), the rings (14 and 15, the wide
/// window's 21) from 22 before (FUN_00072690). A landed press plays the hit (19, the wide window's 20,
/// FUN_00072088) and flashes 16 / 17 / 18 for 3 frames (FUN_0007276c); a decided press hides the button.
/// The rings, and a wide window's button, hide when the press is decided or the window closes (FUN_000721f0,
/// test 55).
///
/// A combo's sequence (mode 1, FUN_00071dc8, FUN_00072c60), its n + 2 buttons moved left by 90 / 60 / 30 / 0 for
/// n = 0–3: slots (anims 22 to 23 + n, frames 0–38) and icons (30 − n to 31, by button: △ 50–73, ○ 0–23, ✕ 75–98,
/// □ 25–48). Button k is i = 3 − n + k: landed, its icon (27 + i) gives way to 32 + i and 37 + i; missed, 42 + i
/// shows (FUN_00071e50). 15 frames after the last button or the miss, 成功 (47) or 失敗 (48) plays over frames
/// 0–34 while the slots play out (40–49) and the icons hide (FUN_000727ec); then all of it hides.
/// A sequence starts on the update before its scene, frame -1 here (`Prompt::before`).
fn prompt_items(p: &Prompt, t: f32) -> Vec<Item> {
    let mut out = vec![];
    let mut push = |anim: usize, frame: f32, x: f32| {
        out.push(Item {
            at: [x, 0.0],
            ..item(PROMPT, anim, frame.max(0.0))
        })
    };
    match &p.input {
        Input::Press(press) => {
            let (due, key, wide) = (press.frame as f32, press.key() as usize, press.wide());
            let decided = p.hits.first().or(p.miss.as_ref()).copied();
            // the battle sets each of these, so each first shows its frame 1 (test 99)
            let gone = match (wide, decided) {
                (false, Some(d)) => d,
                _ => press.end() as f32,
            };
            if t < gone && t >= due - 39.0 {
                push([6, 4, 5, 7, 8, 9, 10][key], t - (due - 40.0), 0.0);
                push(
                    match key {
                        4 | 5 => 12,
                        6 => 13,
                        _ => 11,
                    },
                    t - (due - 40.0),
                    0.0,
                );
            }
            if t < gone && t >= due - 22.0 {
                for a in if wide { &[21][..] } else { &[14, 15] } {
                    push(*a, t - (due - 23.0), 0.0);
                }
            }
            for &h in p.hits.iter().filter(|&&h| t >= h) {
                let (anim, len) = if wide { (20, 22.0) } else { (19, 52.0) };
                if t < h + len {
                    push(anim, t - h + 1.0, 0.0);
                }
                // its count of 3 (FUN_0007276c) goes down once before the first drawn frame: 2 frames show
                if t < h + 2.0 {
                    push(
                        match key {
                            4 | 5 => 17,
                            6 => 18,
                            _ => 16,
                        },
                        t - h + 1.0,
                        0.0,
                    );
                }
            }
        }
        Input::Sequence(buttons) => {
            let n = buttons.len().clamp(2, 5) - 2;
            let x = [-90.0, -60.0, -30.0, 0.0][n];
            // like a press, all of it first shows its frame 1; the slots and icons do so on the update before the
            // scene, so they are on 2 at its frame 0 (test 99)
            let close = p
                .result()
                .map(|_| p.miss.or(p.hits.last().copied()).unwrap() + 15.0);
            let after = close.map_or(-1.0, |c| t - c);
            // the result's frames 1–34, then all of it hides; its slots are gone after 49 (test 99)
            if after >= 34.0 {
                return out;
            }
            for a in (22..=23 + n).filter(|_| after < 9.0) {
                push(
                    a,
                    if after < 0.0 {
                        (t + 2.0).min(38.0)
                    } else {
                        41.0 + after
                    },
                    x,
                );
            }
            for (k, &b) in buttons.iter().enumerate() {
                let i = 3 - n + k;
                if after < 0.0 && p.hits.get(k).is_none_or(|&h| t < h) {
                    let s = [50.0, 0.0, 75.0, 25.0][b as usize & 3];
                    push(27 + i, (s + t + 2.0).min(s + 23.0), x);
                }
                if let Some(&h) = p.hits.get(k).filter(|&&h| t >= h) {
                    push(32 + i, t - h + 1.0, x);
                    push(37 + i, t - h + 1.0, x);
                }
            }
            if let Some(m) = p.miss.filter(|&m| t >= m) {
                push(42 + 3 - n + p.hits.len(), t - m + 1.0, x);
            }
            if after >= 0.0 {
                push(if p.miss.is_some() { 48 } else { 47 }, after + 1.0, 0.0);
            }
        }
        // FUN_00072370 / FUN_0007319c: the start (0x33 at once, 0x36 and 0x37 from 29, 0x38 from 59, 0x39 from
        // 119, tests 69 and 99), then the 12 prompts (anims 0x3E–0x49) and the timer (0x3A, frame = the race's
        // frame); the first prompt loops its button's 4 lit frames until it is made, the others their unlit ones,
        // and a made one plays frames 40–48 (FUN_00072418). They show a frame before the first press counts (test
        // 99). The result (FUN_000724b8, given 1 for the winner by FUN_00039854) hides 0x38–0x3A and shows 0x34 for a
        // win, 0x35 with the prompts playing frames 50–79 (壊) for a loss, for `RACE_RESULT` frames; then the widget
        // is done.
        // The widget starts at its scene's end (`Input::race_intro`). What the battle sets (a made prompt, the result)
        // has stepped once by its first drawn frame, so it starts at its frame 1; what the widget sets itself starts
        // at frame 0 (test 99).
        Input::Race { prompts, start, .. } => {
            let intro = p.input.race_intro().unwrap() as f32;
            let decided = p.race_decided();
            let after = decided.map(|d| t - d).filter(|&a| a >= 0.0);
            let w = t - *start as f32;
            if w < 0.0 || after.is_some_and(|a| a >= crate::battle::RACE_RESULT as f32) {
                return out;
            }
            push(0x33, w, 0.0);
            for (anim, from) in [(0x36, 29.0), (0x37, 29.0), (0x38, 59.0), (0x39, 119.0)] {
                if w >= from && (anim < 0x38 || after.is_none()) {
                    push(anim, w - from, 0.0);
                }
            }
            let shown = t - (intro - 1.0);
            if shown < 0.0 {
                return out;
            }
            let won = after.and(p.result());
            match (after, won) {
                (Some(a), Some(true)) => push(0x34, a + 1.0, 0.0),
                (Some(a), _) => push(0x35, a + 1.0, 0.0),
                (None, _) => push(0x3A, shown.min(crate::battle::RACE as f32 - 1.0), 0.0),
            }
            for (k, &b) in prompts.iter().enumerate() {
                let (lit, unlit) =
                    [(25.0, 20.0), (5.0, 0.0), (35.0, 30.0), (15.0, 10.0)][b as usize & 3];
                let frame = match p.hits.get(k).filter(|&&h| t >= h) {
                    // 壊 is gone once its frames are over (live, test 98's run a2)
                    _ if won == Some(false) && after.unwrap() > 28.0 => continue,
                    _ if won == Some(false) => 51.0 + after.unwrap(),
                    Some(&h) => (41.0 + t - h).min(48.0),
                    None if k == 0 => looped(shown, lit, lit + 4.0),
                    None => unlit,
                };
                push(0x3E + k, frame, 0.0);
            }
        }
    }
    out
}

/// FUN_00072b94: each side's marker on its next prompt, from the race's start (FUN_0007319c) and moved with each
/// of its presses (FUN_00072418), at the prompt's (anim 0x3E + n) node 0x124 + n; hidden once a side has made its
/// 12 and at the result (FUN_000724b8). The CPU's is 0x3D (the widget's +0x28, FUN_00030a6c), side 0's 0x3B.
fn race_markers(
    p: &Prompt,
    t: f32,
    items: &[Item],
    anchor: &impl Fn(u32, usize, f32, Option<u32>) -> [f32; 2],
) -> Vec<Item> {
    let (Input::Race { rival, .. }, Some(intro)) = (&p.input, p.input.race_intro()) else {
        return vec![];
    };
    let intro = intro as f32;
    if t < intro - 1.0 || p.race_decided().is_some_and(|d| t >= d) {
        return vec![];
    }
    let cpu: Vec<f32> = rival.iter().map(|&r| intro + r as f32).collect();
    [(0x3B, &p.hits), (0x3D, &cpu)]
        .into_iter()
        .filter_map(|(anim, made)| {
            let made: Vec<f32> = made.iter().copied().filter(|&h| h <= t).collect();
            let n = made.len();
            (n < 12).then(|| {
                let prompt = items
                    .iter()
                    .find(|i| i.anim == 0x3E + n)
                    .map_or(0.0, |i| i.frame);
                Item {
                    at: anchor(PROMPT, 0x3E + n, prompt, Some(0x124 + n as u32)),
                    ..item(
                        PROMPT,
                        anim,
                        // a press moves the marker to its frame 1, as above
                        t + 1.0 - made.last().copied().unwrap_or(intro),
                    )
                }
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A race (test 69): presses count from the end of the widget's 153-frame start, and the result shows for 45
    /// frames after the race is decided. The prompts show a frame earlier, only the first one lit (test 99).
    #[test]
    fn race_intro_and_result() {
        use crate::battle::RACE_INTRO;
        let race = Input::Race {
            prompts: vec![1; 12],
            rival: vec![],
            start: 0,
        };
        let mut p = Prompt::new(race.clone());
        p.key(1, 100.0);
        assert!(p.hits.is_empty(), "no press during the start");
        let p = Prompt::landed(race);
        let intro = RACE_INTRO as f32;
        assert_eq!(p.hits[0], intro);
        assert_eq!(p.result(), Some(true));
        // the engine's side 0 makes its 12th on race frame 33
        assert_eq!(p.race_over(), Some(intro + 33.0 + 45.0 + 1.0));
        let s = p.sounds();
        for tone in [
            (intro - 1.0, 0x1F),
            (intro + 30.0, 0x1F),
            (intro + 33.0, 10),
        ] {
            assert!(s.contains(&tone), "{tone:?} in {s:?}");
        }
        assert!(
            !s.contains(&(intro + 60.0, 0x1F)),
            "no timer tone after the race"
        );
        assert!(!s.contains(&(intro + 33.0, 0x17)), "no 0x17 on the 12th");
        // over a 50-frame counter line: the widget starts at its end; a wrong button plays 0x19
        let mut p = Prompt::new(Input::Race {
            prompts: vec![1; 12],
            rival: vec![],
            start: 50,
        });
        let intro = intro + 50.0;
        p.key(1, intro - 1.0);
        p.key(0, intro);
        p.key(1, intro + 1.0);
        p.key(4, intro + 2.0);
        assert_eq!(p.hits, [intro + 1.0]);
        assert_eq!(p.wrong, [intro], "L is not a wrong button");
        assert!(p.sounds().contains(&(intro, 0x19)));
        assert!(prompt_items(&p, 49.0).is_empty());
        // button 1: lit 5–8, unlit 0, made 40–48; the timer runs with the prompts
        let frame = |t: f32, anim: usize| {
            let i = prompt_items(&p, t).into_iter().find(|i| i.anim == anim);
            i.map(|i| i.frame)
        };
        assert_eq!(frame(intro - 2.0, 0x3E), None);
        assert_eq!(frame(intro - 1.0, 0x3E), Some(5.0));
        assert_eq!(frame(intro - 1.0, 0x3A), Some(0.0));
        assert_eq!(frame(intro, 0x3E), Some(6.0));
        assert_eq!(frame(intro + 1.0, 0x3E), Some(41.0));
        assert_eq!(frame(intro + 20.0, 0x3E), Some(48.0));
        assert_eq!(
            frame(intro + 20.0, 0x3F),
            Some(0.0),
            "the next prompt is not lit"
        );
        // side 0 made 1: its marker on prompt 1; the CPU none: on prompt 0
        let at =
            |_: u32, anim: usize, _: f32, node: Option<u32>| [anim as f32, node.unwrap() as f32];
        let m: Vec<_> = race_markers(&p, intro + 2.0, &[], &at)
            .iter()
            .map(|i| (i.anim, i.at))
            .collect();
        assert_eq!(m, [(0x3B, [63.0, 293.0]), (0x3D, [62.0, 292.0])]);
    }

    /// The bar waits 30 frames, moves for 30 and the widget lands 4 frames after the battle's value; gauges step 10.
    #[test]
    fn meters_ease() {
        let mut s = Shown::default();
        s.set(
            Meters {
                bar: 300,
                gauge: [25, 0],
            },
            false,
            None,
        );
        let mut bars = vec![];
        for _ in 0..70 {
            s.step();
            bars.push(s.meters.bar);
        }
        assert!(bars[..30].iter().all(|&b| b == 0));
        // frame 31: the battle's bar is 300 × 3 / 100 = 9, the widget shows a fifth of it
        assert_eq!(bars[30], 1);
        assert!(bars.windows(2).all(|w| w[0] <= w[1]));
        assert!(bars[58] < 300);
        assert_eq!(bars[63], 300);
        assert_eq!(s.meters.gauge, [25, 0]);
        // a round's start jumps
        s.set(Meters::default(), true, None);
        assert_eq!(s.meters, Meters::default());
    }

    /// The battle screen's tones (test 53): a round's title, a card's push, gauges rising, falling and filling.
    #[test]
    fn screen_tones() {
        let mut s = Shown::default();
        let steps = |s: &mut Shown, n: usize| -> Vec<(usize, i32)> {
            (0..n)
                .flat_map(|i| {
                    s.step();
                    s.tones().into_iter().map(move |t| (i, t))
                })
                .collect()
        };
        s.set(
            Meters {
                bar: 0,
                gauge: [0, 990],
            },
            true,
            None,
        );
        // a round's title comes 2 updates in
        assert_eq!(steps(&mut s, 62), [(3, 28), (33, 28)]);
        let mut later = s.clone();
        later.set(Meters::default(), true, None);
        assert_eq!(steps(&mut later, 63), [(3, 28), (33, 28)]);
        // side 1's gauge rises 990 -> 1000 and fills; then its card pushes 350 against side 0 when the bar starts
        // moving, its gauge emptied
        let card = |side, combo| Banner {
            side,
            kind: 0,
            matchup: 2,
            pct: 100,
            combo,
            next: (combo == 2).then_some((0, 0)),
            cut_in: false,
        };
        s.set(
            Meters {
                bar: 0,
                gauge: [0, 1000],
            },
            false,
            None,
        );
        assert_eq!(s.tones(), [20]);
        assert_eq!(steps(&mut s, 2), [(0, 22)]);
        s.set(
            Meters {
                bar: -350,
                gauge: [0, 0],
            },
            false,
            Some(&card(1, 0)),
        );
        assert_eq!(s.tones(), [21]);
        // the defender's reply before the bar moves keeps the card's push waiting
        assert_eq!(steps(&mut s, 10), []);
        s.set(
            Meters {
                bar: -350,
                gauge: [0, 0],
            },
            false,
            None,
        );
        assert_eq!(steps(&mut s, 30), [(19, 18), (19, 15)]);
        // side 0's combo line pushes 100: 23 for its queued next line, 13 for the push
        s.set(
            Meters {
                bar: -250,
                gauge: [0, 0],
            },
            false,
            Some(&card(0, 2)),
        );
        assert_eq!(s.tones(), [23]);
        assert_eq!(steps(&mut s, 40), [(29, 13)]);
        // a card cut on its frame 52: 割込's 0x1A on its frame 46, with anim 49 from frame 1 (test 99)
        s.set(
            Meters {
                bar: -250,
                gauge: [0, 0],
            },
            false,
            Some(&card(0, 0)),
        );
        s.cut_at(Some(52));
        s.tones();
        let at: Vec<_> = steps(&mut s, 52)
            .into_iter()
            .filter(|t| t.1 == 0x1A)
            .collect();
        assert_eq!((at, s.fx().cut), (vec![(46, 0x1A)], Some(6.0)));
        assert_eq!(push_tones(0, 0), Vec::<i32>::new());
        assert_eq!(push_tones(299, 1), [13]);
        assert_eq!(push_tones(-299, 1), [17]);
        assert_eq!(push_tones(300, 0), [14]);
    }

    #[test]
    fn meters_ease_as_live() {
        // testing.md test 35: the tutorial's second card moves the bar from -302 to 50; the bar widget's value on
        // each frame of the move, read from the game
        let mut s = Shown::default();
        s.set(
            Meters {
                bar: -302,
                gauge: [0, 0],
            },
            true,
            None,
        );
        s.set(
            Meters {
                bar: 50,
                gauge: [0, 0],
            },
            false,
            None,
        );
        let shown: Vec<i32> = (0..64)
            .map(|_| {
                s.step();
                s.meters.bar
            })
            .collect();
        let game = [
            -300, -296, -290, -283, -275, -266, -257, -247, -237, -226, -216, -205, -194, -183,
            -171, -160, -149, -137, -125, -114, -102, -90, -79, -67, -55, -44, -32, -20, -9, 2, 14,
            26, 38, 50,
        ];
        assert!(shown[..30].iter().all(|&b| b == -302));
        assert_eq!(shown[30..], game);
    }

    #[test]
    fn subtitle_pages() {
        let t = "a\nb\nc\nd\ne";
        // hidden until the font is ready; the counter (frame + 2) must pass the page time
        assert_eq!(subtitle_page(t, 1.0, 20), "");
        assert_eq!(subtitle_page(t, 2.0, 20), "a\nb");
        assert_eq!(subtitle_page(t, 18.0, 20), "a\nb");
        assert_eq!(subtitle_page(t, 19.0, 20), "c\nd");
        assert_eq!(subtitle_page(t, 500.0, 20), "e");
        // no time: 12 frames a page; two rows are one page
        assert_eq!(subtitle_page(t, 13.0, -1), "c\nd");
        assert_eq!(subtitle_page(t, 23.0, -1), "c\nd");
        assert_eq!(subtitle_page(t, 24.0, -1), "e");
        assert_eq!(subtitle_page("a\nb", 500.0, -1), "a\nb");
        // past three pages the text is dropped
        assert_eq!(subtitle_page("1\n2\n3\n4\n5\n6\n7", 500.0, 1), "5\n6");
        assert_eq!(subtitle_page("", 20.0, 1), "");
        // logged live (test 99): 1, 1, 2, 4 and 9 runs
        for (text, frame) in [
            ("きみを更生させてみせます", 3.0),
            ("あー、やだやだ　汚らわしい汚らわしい", 4.0),
            ("いくらなんでも失礼過ぎるだろうが！", 5.0),
            (
                "お前、僕をそんなレベルのマニアックな変態だと\n思ってたのか！？",
                9.0,
            ),
            (
                "いや、違う違う違う！　自分のマニア度を不当に低\n\
                 く評価されていることに対して怒ったわけじゃない！",
                15.0,
            ),
        ] {
            assert_eq!(subtitle_shows(text), frame, "{text}");
        }
    }

    #[test]
    fn card_column_cuts_at_13() {
        assert_eq!(card_column("あい\nうえ"), "あいうえ");
        assert_eq!(card_column(&"字".repeat(13)), "字".repeat(13));
        assert_eq!(card_column(&"字".repeat(14)), "字".repeat(13) + "…");
    }

    #[test]
    fn side0_banner_and_held_icon() {
        let card = |side, kind| Banner {
            side,
            kind,
            matchup: 0,
            pct: 100,
            combo: 0,
            next: None,
            cut_in: false,
        };
        let mut s = Shown::default();
        s.set(Meters::default(), true, None);
        s.set(Meters::default(), false, Some(&card(1, 2)));
        let cards = |s: &Shown, b: Option<Banner>, t| {
            let v = View {
                fx: s.fx(),
                meters: Meters::default(),
                under: [0; 2],
                chr: 9,
                hand: None,
                subtitle: false,
                round: None,
                ended: None,
                banner: b.map(|b| (b, t)),
                prompt: None,
                carried: None,
                t: 0.0,
            };
            let it = items(&v, |_, _, _, _| [0.0; 2]);
            it.iter()
                .filter(|i| i.file == CARDS)
                .map(|i| (i.anim, i.frame))
                .collect::<Vec<_>>()
        };
        // side 1's own card draws its icon (26, 紙) once, not the held copy too
        assert_eq!(cards(&s, Some(card(1, 2)), 60.0)[0], (26, 48.0));
        assert_eq!(
            cards(&s, Some(card(1, 2)), 60.0)
                .iter()
                .filter(|i| i.0 == 26)
                .count(),
            1
        );
        // side 0's card (13, 石): before frame 27 the hand's decide (anim 0 from 124) with the front card's icon
        // (10) and, to frame 16, the 決 emblem (62); then the hand closes (241..) as the icon flies in, then 属性
        // (46) at 37; side 1's 紙 held throughout
        assert_eq!(
            cards(&s, Some(card(0, 0)), 2.0),
            [(0, 126.0), (10, 10.0), (62, 6.0), (26, 48.0)]
        );
        assert_eq!(
            cards(&s, Some(card(0, 0)), 20.0),
            [(0, 144.0), (10, 10.0), (26, 48.0)]
        );
        assert_eq!(
            cards(&s, Some(card(0, 0)), 30.0),
            [(0, 244.0), (13, 3.0), (26, 48.0)]
        );
        assert_eq!(
            cards(&s, Some(card(0, 0)), 40.0),
            [(13, 13.0), (46, 3.0), (47, 3.0), (26, 48.0)]
        );
        // side 0's icon and row are gone on the update after their last frames, 64 and 54
        assert_eq!(cards(&s, Some(card(0, 0)), 91.0)[0], (13, 64.0));
        assert_eq!(cards(&s, Some(card(0, 0)), 92.0), [(26, 48.0)]);
        // side 1's are on frame 2 at the scene's start; its row goes on frame 53 and its icon stays
        assert_eq!(
            cards(&s, Some(card(1, 2)), 0.0),
            [(26, 2.0), (54, 2.0), (55, 2.0)]
        );
        assert_eq!(cards(&s, Some(card(1, 2)), 53.0), [(26, 48.0)]);
        // a scene with no card (a reply, the choice) shows only the held icon
        assert_eq!(cards(&s, None, 5.0), [(26, 48.0)]);
        // side 1 playing no card drops it (FUN_00075f50, test 96); side 0 playing none keeps it
        s.no_card(0);
        assert_eq!(cards(&s, None, 5.0), [(26, 48.0)]);
        s.no_card(1);
        assert_eq!(cards(&s, None, 5.0), []);
        s.set(Meters::default(), false, Some(&card(1, 2)));
        assert_eq!(cards(&s, None, 5.0), [(26, 48.0)]);
        // the round's start drops it
        s.set(Meters::default(), true, None);
        assert_eq!(cards(&s, None, 20.0), []);
    }

    #[test]
    fn hand_decide_anchors() {
        let v = |combo, cut_in, t| View {
            fx: Shown::default().fx(),
            meters: Meters::default(),
            under: [0; 2],
            chr: 9,
            hand: None,
            subtitle: false,
            round: None,
            ended: None,
            banner: Some((
                Banner {
                    side: 0,
                    kind: 1,
                    matchup: 0,
                    pct: 100,
                    combo,
                    next: None,
                    cut_in,
                },
                t,
            )),
            prompt: None,
            carried: None,
            t: 0.0,
        };
        // the anchor says which node and frame were asked: x = node × 1000 + frame
        let at = |v: &View, file, anim| {
            items(v, |_, _, f, n| [n.unwrap_or(0) as f32 * 1000.0 + f, 0.0])
                .iter()
                .find(|i| i.file == file && i.anim == anim)
                .map(|i| i.at)
        };
        // the decide: text and emblem on node 1 at the decide's frame; the close: the text on node 3
        assert_eq!(at(&v(0, false, 2.0), CARD_TEXT, 0), Some([1126.0, -100.0]));
        assert_eq!(at(&v(0, false, 2.0), CARDS, 62), Some([1126.0, 0.0]));
        assert_eq!(at(&v(0, false, 30.0), CARD_TEXT, 0), Some([3244.0, -100.0]));
        // gone from scene frame 40, and not drawn for a cut-in card; a combo's starter plays the same (test 99)
        assert_eq!(at(&v(0, false, 40.0), CARD_TEXT, 0), None);
        assert_eq!(at(&v(1, false, 2.0), CARD_TEXT, 0), Some([1126.0, -100.0]));
        assert_eq!(at(&v(0, true, 2.0), CARDS, 0), None);
        // a combo's later line: no decide, its card leaves the hand's place (anim 9 from 21, text on node 0x21) and
        // its icon flies in from frame 1
        assert_eq!(at(&v(2, false, 2.0), CARDS, 0), None);
        assert_eq!(at(&v(2, false, 2.0), CARD_TEXT, 0), Some([33023.0, -100.0]));
        assert_eq!(at(&v(2, false, 4.0), CARD_TEXT, 0), None);
        let anim = |v: &View, anim| {
            let it = items(v, |_, _, _, _| [0.0; 2]);
            it.iter()
                .find(|i| i.file == CARDS && i.anim == anim)
                .map(|i| i.frame)
        };
        assert_eq!(anim(&v(2, false, 2.0), 19), Some(3.0));
        // the next card (紙) waits there: from frame 28 of the starter, from 4 of a later line; its frame loops
        let next = |combo, t| {
            let mut v = v(combo, false, t);
            v.banner.as_mut().unwrap().0.next = Some((2, 500));
            [anim(&v, 9), anim(&v, 27)]
        };
        assert_eq!(next(1, 27.0), [None, None]);
        assert_eq!(next(1, 30.0), [Some(2.0), Some(2.0)]);
        assert_eq!(next(2, 4.0), [Some(0.0), Some(0.0)]);
        assert_eq!(next(2, 24.0), [Some(5.0), Some(5.0)]);
    }

    #[test]
    fn icon_states() {
        let card = |side, combo| Banner {
            side,
            kind: 0,
            matchup: 2,
            pct: 100,
            combo,
            next: None,
            cut_in: false,
        };
        let m = |bar, g0| Meters {
            bar,
            gauge: [g0, 0],
        };
        let mut s = Shown::default();
        s.set(m(0, 0), true, None);
        assert_eq!(icon_anims(&s.fx.icon), [(1, 0.0)]);
        // side 0's combo pushes 200: state 8 once the bar starts moving (30 frames), idle again once the widget's
        // blend is done
        s.set(m(200, 0), false, Some(&card(0, 1)));
        let states = |s: &mut Shown, n| {
            (0..n)
                .map(|_| {
                    s.step();
                    s.fx.icon.state
                })
                .collect::<Vec<_>>()
        };
        let seen = states(&mut s, 80);
        assert_eq!((seen[28], seen[29]), (0, 8));
        assert_eq!(seen[79], 0);
        // side 1 pushes 400 against side 0: state 3, its anims 3, 7 and 8 from frame 0
        s.set(m(-200, 0), false, Some(&card(1, 0)));
        let seen = states(&mut s, 30);
        assert_eq!(seen[29], 3);
        assert_eq!(icon_anims(&s.fx.icon), [(3, 1.0), (7, 1.0), (8, 1.0)]);
        // the player's gauge filling: anim 11 over 0-20, 6-14 hidden, then hidden too
        s.set(m(-200, 1000), false, None);
        states(&mut s, 100);
        assert_eq!(s.fx.icon.full, Some(1.0));
        assert_eq!(icon_anims(&s.fx.icon)[1..], [(11, 1.0)]);
        states(&mut s, 21);
        assert!(icon_anims(&s.fx.icon).iter().all(|&(a, _)| a < 6));
        assert_eq!(s.fx().gauge[0].map(|f| f.0), Some(7));
        // a special: state 7 from its start line until a missed press's line 4 or the line after a lost race
        for lost in [false, true] {
            s.coming(0, battle::special_line(0, false));
            s.coming(0, 2);
            s.line_over((0, 1));
            s.step();
            assert_eq!(icon_anims(&s.fx.icon), [(2, 1.0), (12, 1.0)]);
            if lost {
                s.line_over((0, battle::race_line(true, false)));
            } else {
                s.coming(0, 4);
            }
            assert_eq!(s.fx.icon.state, 0);
        }
        // the bar at 1000 shows the round won only once the round is over
        s.set(m(1000, 1000), false, Some(&card(0, 0)));
        states(&mut s, 120);
        assert_eq!(s.fx.icon.state, 0);
        s.turn_over((0, 3), 1, Some(1));
        s.step();
        assert_eq!(icon_anims(&s.fx.icon), [(4, 1.0), (9, 1.0)]);
    }

    #[test]
    fn carried_prompt() {
        use crate::battle::Press;
        let view = |carried| View {
            fx: Default::default(),
            meters: Meters::default(),
            under: [0; 2],
            chr: 0,
            hand: None,
            subtitle: false,
            round: None,
            ended: None,
            banner: None,
            prompt: None,
            carried,
            t: 0.0,
        };
        let prompt_anims = |v: &View| -> Vec<(usize, f32)> {
            let it = items(v, |_, _, _, _| [0.0; 2]);
            it.iter()
                .filter(|i| i.file == PROMPT)
                .map(|i| (i.anim, i.frame))
                .collect()
        };
        // ○ due on 240, landed on 238: its scene ends on 240; the flash's last frame and the hit go on
        let mut p = Prompt::new(Input::Press(Press {
            button: 1,
            frame: 240,
            width: 8,
            n: 1,
        }));
        p.key(1, 238.0);
        assert_eq!(
            prompt_anims(&view(Some((p.clone(), 239.0)))),
            [(16, 2.0), (19, 2.0)]
        );
        assert_eq!(prompt_anims(&view(Some((p, 240.0)))), [(19, 3.0)]);
        // a missed sequence: 失敗 (48) goes on, its slots playing out (22, 23) do not
        let mut s = Prompt::new(Input::Sequence(vec![1, 2, 0]));
        s.key(3, 9.0);
        assert_eq!(prompt_anims(&view(Some((s, 30.0)))), [(48, 7.0)]);
    }

    #[test]
    fn meters_pick_frames() {
        let view = |bar, gauge| View {
            fx: Default::default(),
            meters: Meters { bar, gauge },
            under: [499; 2],
            chr: 0,
            hand: None,
            subtitle: false,
            round: None,
            ended: None,
            banner: None,
            prompt: None,
            carried: None,
            t: 0.0,
        };
        let it = items(&view(0, [104, 500]), |_, _, _, _| [240.0, 15.0]);
        // 104: ring 1 at 37; 500: ring 1 full, ring 2 at frame 1; the bar at its middle frame 100
        assert_eq!(it[0], item(GAUGES, 0, 37.0));
        assert_eq!(it[3], item(GAUGES, 4, 1.0));
        assert_eq!(it[6], item(BAR, 1, 100.0));
        assert_eq!(it.last().unwrap().at, [240.0, 15.0]);
        // a full gauge loops its glow; the player's label becomes the △ glow while side 0 may choose
        let mut v = view(-1000, [1000, 0]);
        v.fx.middle = Middle::Special;
        let it = items(&v, |_, _, _, _| [0.0; 2]);
        assert_eq!(it[0], item(GAUGES, 2, 20.0));
        assert_eq!(it[1], item(GAUGES, 12, 0.0));
        assert_eq!(it[5], item(BAR, 1, 0.0));
    }

    /// The △ comes with side 0's next choice, not as the gauge fills, and not once its special is used up (test 102).
    #[test]
    fn full_gauge_waits_for_a_choice() {
        let full = Meters {
            bar: 0,
            gauge: [1000, 0],
        };
        let mut s = Shown::default();
        s.choosing(true);
        s.set(full, false, None);
        (0..100).for_each(|_| s.step());
        assert_eq!(s.fx.middle, Middle::Empty);
        s.choosing(true);
        assert_eq!(s.fx.middle, Middle::Special);
        s.choosing(false);
        assert_eq!(s.fx.middle, Middle::Label);
        s.choosing(true);
        s.turn_over((1, 60), 1, Some(0));
        assert_eq!(s.fx.middle, Middle::Label);
        // the CPU's reply ends side 0's turn, another line of the CPU's does not
        s.choosing(true);
        s.turn_over((1, 60), 1, None);
        assert_ne!(s.fx.middle, Middle::Label);
        s.turn_over((1, battle::reply_line(1)), 1, None);
        assert_eq!(s.fx.middle, Middle::Label);
        s.mark(0);
        s.choosing(true);
        assert_eq!(s.fx.middle, Middle::Label);
    }

    #[test]
    fn used_up_mark_plays_once_and_stays() {
        let mut s = Shown::default();
        s.set(Meters::default(), true, None);
        assert_eq!(s.fx.used, [None, None]);
        // side 1 counters: its mark (anim 15) starts at frame 0, plays to 5 and holds
        s.mark(1);
        for _ in 0..8 {
            s.step();
        }
        let mut view = View {
            fx: s.fx,
            meters: Meters::default(),
            under: [0; 2],
            chr: 0,
            hand: None,
            subtitle: false,
            round: None,
            ended: None,
            banner: None,
            prompt: None,
            carried: None,
            t: 0.0,
        };
        let it = items(&view, |_, _, _, _| [0.0; 2]);
        assert!(it.contains(&item(GAUGES, 15, 5.0)));
        assert!(!it.iter().any(|i| i.file == GAUGES && i.anim == 14));
        // a new round plays it again: its frame 1 on the start line's frame 2, with the HUD; its special's start plays
        // it again
        s.set(Meters::default(), true, None);
        for t in 0..=65 {
            s.step();
            (view.fx, view.round) = (s.fx, Some((1, t as f32)));
            let it = items(&view, |_, _, _, _| [0.0; 2]);
            assert_eq!(it.iter().any(|i| i.file == GAUGES), t == 65);
            assert_eq!(it.contains(&item(GAUGES, 15, 1.0)), t == 65);
        }
        s.mark(1);
        assert_eq!(s.fx.used, [None, Some(0.0)]);
    }

    /// A view of a scene with nothing in play.
    fn view() -> View {
        View {
            fx: Default::default(),
            meters: Meters::default(),
            under: [0; 2],
            chr: 0,
            hand: None,
            subtitle: false,
            round: None,
            ended: None,
            banner: None,
            prompt: None,
            carried: None,
            t: 0.0,
        }
    }

    #[test]
    fn combo_ends_and_card_plays_on() {
        let card = |side, combo, next| Banner {
            side,
            kind: 0,
            matchup: 0,
            pct: 100,
            combo,
            next,
            cut_in: false,
        };
        // a chosen card's decide starts 4 updates early, a combo's next line and side 1's card 1
        assert_eq!(
            [(0, 0), (0, 1), (0, 2), (1, 0)].map(|(s, c)| lead_in(&card(s, c, None))),
            [4, 4, 1, 1]
        );
        assert_eq!(
            lead_in(&Banner {
                cut_in: true,
                ..card(1, 0, None)
            }),
            0
        );
        // test 99, run e1: the count goes at once, the waiting card after 5 updates, the border after 9
        let line = card(0, 1, Some((1, 100)));
        let mut s = Shown::default();
        s.set(Meters::default(), false, Some(&line));
        for _ in 0..60 {
            s.step();
        }
        s.end_combo(&line);
        let mut counts = [0; 3];
        for i in 0..20 {
            s.step();
            let v = View {
                fx: s.fx(),
                banner: Some((line, 60.0 + i as f32)),
                ..view()
            };
            let it = items(&v, |_, _, _, _| [0.0; 2]);
            for (n, (file, anim)) in counts.iter_mut().zip([(BAR, 4), (CARDS, 9), (BAR, 2)]) {
                *n += it.iter().any(|i| (i.file, i.anim) == (file, anim)) as i32;
            }
        }
        assert_eq!(counts, [0, 5, 9]);
        // the starter's count shows 1 update early, its decide 4
        let early = |t| {
            let it = items(
                &View {
                    banner: Some((line, t)),
                    ..view()
                },
                |_, _, _, _| [0.0; 2],
            );
            [(BAR, 4), (CARDS, 0)].map(|p| it.iter().any(|i| (i.file, i.anim) == p))
        };
        assert_eq!(
            [-4.0, -2.0, -1.0].map(early),
            [[false, true], [false, true], [true; 2]]
        );
        // side 0's icon plays on through side 1's scene: 27 + 65 updates from its own card's frame 0
        s = Shown::default();
        s.set(Meters::default(), false, Some(&card(0, 0, None)));
        for _ in 0..80 {
            s.step();
        }
        s.set(Meters::default(), false, None);
        let shows = (0..40).filter(|_| {
            s.step();
            let v = View {
                fx: s.fx(),
                ..view()
            };
            items(&v, |_, _, _, _| [0.0; 2])
                .iter()
                .any(|i| (i.file, i.anim) == (CARDS, 13))
        });
        assert_eq!(shows.count(), 92 - 80);
    }

    /// Tests 98 and 102: the clear colour alone on updates 0, 1 and 62, the title from 2 and 開始 from 31, the HUD
    /// back 2 updates after the start line's frame 0 (63). A round's end keeps the HUD to the loser's line's frame
    /// 48, then shows the card alone.
    #[test]
    fn round_start_and_end() {
        let mut view = View {
            fx: Default::default(),
            meters: Meters::default(),
            under: [0; 2],
            chr: 0,
            hand: None,
            subtitle: false,
            round: None,
            ended: None,
            banner: None,
            prompt: None,
            carried: None,
            t: 0.0,
        };
        let mut shows = |round, ended| {
            (view.round, view.ended) = (round, ended);
            let it = items(&view, |_, _, _, _| [0.0; 2]);
            (it.len(), it.first().map(|i| (i.file, i.anim, i.frame)))
        };
        assert_eq!(
            (0..90).filter(|&t| flat(t as f32)).collect::<Vec<_>>(),
            [0, 1, 62]
        );
        for (round, t, first) in [
            (0, 2.0, Some((ROUND, 1, 0.0))),
            (1, 1.0, None),
            (1, 2.0, Some((ROUND, 2, 0.0))),
            (1, 30.0, Some((ROUND, 2, 0.0))),
            (1, 31.0, Some((ROUND, 4, 0.0))),
            (1, 62.0, None),
            (1, 64.0, None),
            (1, 65.0, Some((GAUGES, 0, 0.0))),
        ] {
            assert_eq!(
                shows(Some((round, t)), None).1,
                first,
                "round {round}, update {t}"
            );
        }
        assert_eq!(shows(None, Some((0, 1, 48.0))).1, Some((GAUGES, 0, 0.0)));
        assert_eq!(
            shows(None, Some((0, 1, 49.0))),
            (3, Some((ROUND_CARD, 2, 1.0)))
        );
        assert_eq!(
            shows(None, Some((0, 0, 90.0))),
            (3, Some((ROUND_CARD, 0, 42.0)))
        );
    }

    #[test]
    fn card_text_sits_above_the_front_cards_node() {
        let v = View {
            fx: Default::default(),
            meters: Meters::default(),
            under: [0; 2],
            chr: 9,
            hand: Some(Hand {
                kinds: [Some(0), None, None],
                front: 0,
                turn: None,
                open: 0.0,
                marks: [None; 3],
                short: None,
            }),
            subtitle: false,
            round: None,
            ended: None,
            banner: None,
            prompt: None,
            carried: None,
            t: 0.0,
        };
        let it = items(&v, |id, _, _, node| match (id, node) {
            (CARDS, Some(3)) => [200.0, 250.0],
            _ => [0.0; 2],
        });
        let card = it.iter().find(|i| i.file == CARD_TEXT).unwrap();
        assert_eq!(card.at, [200.0, 150.0]);
        assert_eq!(card.frame, 1.0);
    }

    /// After a missed sequence the starter's icon and 属性 row play again, 6 updates after the combo's end (which its
    /// first step() counts as 1), on the frames they had as its scene's 27 + 10 (test 102).
    #[test]
    fn missed_combo_plays_its_banner_again() {
        let b = Banner {
            side: 0,
            kind: 0,
            matchup: 2,
            pct: 100,
            combo: 1,
            next: Some((1, 9)),
            cut_in: false,
        };
        let row = |x| {
            let v = View {
                fx: Fx {
                    out: Some((b, x)),
                    ..Default::default()
                },
                meters: Meters::default(),
                under: [0; 2],
                chr: 0,
                hand: None,
                subtitle: false,
                round: None,
                ended: None,
                banner: Some((b, 200.0)),
                prompt: None,
                carried: None,
                t: 0.0,
            };
            let it = items(&v, |_, _, _, _| [0.0; 2]);
            [13, 46].map(|a| {
                it.iter()
                    .find(|i| i.file == CARDS && i.anim == a)
                    .map(|i| i.frame)
            })
        };
        assert_eq!(
            [row(6.0), row(7.0), row(61.0)],
            [[None; 2], [Some(10.0), Some(0.0)], [Some(64.0), Some(54.0)]]
        );
        // side 0's next card ends it, the CPU's does not
        let mut s = Shown::default();
        s.end_combo(&b);
        let card = |side| Banner {
            side,
            combo: 0,
            next: None,
            ..b
        };
        s.set(Meters::default(), false, Some(&card(1)));
        assert!(s.fx.out.is_some());
        s.set(Meters::default(), false, Some(&card(0)));
        assert!(s.fx.out.is_none());
    }

    /// A push of 300 shakes the bar from its move's start until 9 updates after its end, a smaller one does not.
    #[test]
    fn hard_push_shakes() {
        let shakes = |push| {
            let mut s = Shown::default();
            let b = Banner {
                side: 0,
                kind: 0,
                matchup: 2,
                pct: 100,
                combo: 0,
                next: None,
                cut_in: false,
            };
            s.set(Meters::default(), true, None);
            s.set(
                Meters {
                    bar: push,
                    gauge: [0; 2],
                },
                false,
                Some(&b),
            );
            (0..100)
                .map(|_| {
                    s.step();
                    s.shaking > 0
                })
                .collect::<Vec<_>>()
        };
        assert!(shakes(299).iter().all(|&x| !x));
        let on = shakes(300);
        assert_eq!(
            (
                on.iter().position(|&x| x),
                on.iter().filter(|&&x| x).count()
            ),
            (Some(30), 38)
        );
    }

    #[test]
    fn hand_turn() {
        let v = |turn, open| View {
            fx: Default::default(),
            meters: Meters::default(),
            under: [0; 2],
            chr: 9,
            hand: Some(Hand {
                kinds: [Some(0), Some(1), Some(2)],
                front: 1,
                turn,
                open,
                marks: [Some(31), None, None],
                short: None,
            }),
            subtitle: false,
            round: None,
            ended: None,
            banner: None,
            prompt: None,
            carried: None,
            t: 0.0,
        };
        // the anchor's x is node × 1000 + frame, so the items show which node and frame they sit on
        let anchor = |id, anim, f: f32, node: Option<u32>| match (id, anim, node) {
            (CARDS, 0, Some(n)) => [n as f32 * 1000.0 + f, 200.0],
            (CARDS, 1, Some(6)) => [5.0, 6.0],
            _ => [0.0; 2],
        };
        let find = |it: &[Item], file, anim| {
            it.iter()
                .find(|i| i.file == file && i.anim == anim)
                .copied()
        };
        // → from slot 0, 2 updates in: anim 0 on frame 33, the new text on node 2 at 96 / 255, the old one's on
        // node 3, the right arrow on 12, the old card's icon (石, anim 10) fading on 22
        let it = items(&v(Some((0, true, 2.5)), 0.0), anchor);
        assert_eq!(find(&it, CARDS, 0).unwrap().frame, 33.0);
        let new = find(&it, CARD_TEXT, 0).unwrap();
        assert_eq!((new.at, new.frame), ([2033.0, 100.0], 96.0 / 255.0));
        let old = find(&it, CARD_TEXT, 1).unwrap();
        assert_eq!((old.at, old.frame), ([3033.0, 100.0], 1.0 - 96.0 / 255.0));
        assert_eq!(find(&it, CARDS, 7).unwrap().frame, 12.0);
        assert_eq!(find(&it, CARDS, 6).unwrap().frame, 0.0);
        assert_eq!(find(&it, CARDS, 10).unwrap().frame, 22.0);
        assert!(find(&it, CARDS, 16).is_none());
        // its mark (連撃) fades out with it, and the new front card, without one, has no □
        assert_eq!(find(&it, CARDS, 31).unwrap().frame, 23.0);
        assert!(find(&it, CARDS, 5).is_none());
        // ← : frames 41–44 and node 4
        let it = items(&v(Some((2, false, 0.0)), 0.0), anchor);
        assert_eq!(find(&it, CARDS, 0).unwrap().frame, 41.0);
        assert_eq!(find(&it, CARD_TEXT, 0).unwrap().at, [4041.0, 100.0]);
        assert_eq!(find(&it, CARDS, 6).unwrap().frame, 10.0);
        // 6 updates after the key the turn is over: one text, on node 3, the idle loop restarted on 10 two updates
        // ago, and the new icon (鋏) fading in on frame 2
        let it = items(&v(Some((0, true, 6.0)), 0.0), anchor);
        assert!(find(&it, CARD_TEXT, 1).is_none());
        assert_eq!(find(&it, CARD_TEXT, 0).unwrap().at[0], 3012.0);
        assert_eq!(find(&it, CARDS, 16).unwrap().frame, 2.0);
        // the time bar on anim 1's node 6: frame 0 at the opening, 100 − 75 × 100 / 150 = 50 after 75 updates
        let bar = find(&items(&v(None, 0.0), anchor), CARDS, 2).unwrap();
        assert_eq!((bar.at, bar.frame), ([5.0, 6.0], 0.0));
        assert_eq!(
            find(&items(&v(None, 75.0), anchor), CARDS, 2)
                .unwrap()
                .frame,
            50.0
        );
        assert_eq!(
            find(&items(&v(None, 400.0), anchor), CARDS, 2)
                .unwrap()
                .frame,
            100.0
        );
    }

    #[test]
    fn combo_counter_pieces() {
        let counter = |side, combo, t| {
            let b = Banner {
                side,
                kind: 0,
                matchup: 2,
                pct: 100,
                combo,
                next: None,
                cut_in: false,
            };
            let v = View {
                fx: Default::default(),
                meters: Meters::default(),
                under: [0; 2],
                chr: 9,
                hand: None,
                subtitle: false,
                round: None,
                ended: None,
                banner: Some((b, t)),
                prompt: None,
                carried: None,
                t: 0.0,
            };
            let it = items(&v, |_, _, _, _| [0.0; 2]);
            it.iter()
                .filter(|i| i.file == BAR && i.anim >= 2)
                .map(|i| (i.anim, i.frame, i.at[0]))
                .collect::<Vec<_>>()
        };
        // a normal card shows none
        assert!(counter(0, 0, 5.0).is_empty());
        // side 1's third play, 25 frames in (its anims on 27, test 99): the glow (never moved) pulsing, 連, 參 (anim
        // 18) at its last frame, small 3
        assert_eq!(
            counter(1, 3, 25.0),
            [
                (2, 17.0, 0.0),
                (4, 0.0, 300.0),
                (18, 19.0, 300.0),
                (14, 2.0, 300.0)
            ]
        );
        // side 0's tenth play: the red 拾 with small 1 and 0
        assert_eq!(
            counter(0, 10, 4.0),
            [
                (2, 6.0, 0.0),
                (4, 0.0, 0.0),
                (5, 6.0, 0.0),
                (14, 9.0, 0.0),
                (15, 0.0, 0.0)
            ]
        );
        // the twelfth: 貳 (anim 17) and the white 拾, small 1 and 2
        assert_eq!(
            counter(0, 12, 4.0)[2..],
            [
                (17, 6.0, 0.0),
                (25, 6.0, 0.0),
                (14, 1.0, 0.0),
                (15, 0.0, 0.0)
            ]
        );
    }

    #[test]
    fn prompts() {
        use crate::battle::Press;
        let anims = |p: &Prompt, t| {
            let mut a: Vec<(usize, f32)> = prompt_items(p, t)
                .iter()
                .map(|i| (i.anim, i.frame))
                .collect();
            a.sort_by_key(|i| i.0);
            a
        };
        // KYM's ○ due on 240: the button from 201, the rings from 218, both from their frame 1 (test 99); landed on
        // 238, the hit and a 2-frame flash
        let mut p = Prompt::new(Input::Press(Press {
            button: 1,
            frame: 240,
            width: 8,
            n: 1,
        }));
        assert!(anims(&p, 200.0).is_empty());
        assert_eq!(anims(&p, 201.0), [(4, 1.0), (11, 1.0)]);
        assert_eq!(
            anims(&p, 220.0),
            [(4, 20.0), (11, 20.0), (14, 3.0), (15, 3.0)]
        );
        p.key(0, 236.0); // a wrong key inside the window (233-241) misses
        assert_eq!(p.result(), Some(false));
        let mut p = Prompt::new(p.input);
        p.key(0, 200.0); // outside the window a wrong key does nothing
        p.key(1, 238.0);
        assert_eq!(p.result(), Some(true));
        assert_eq!(anims(&p, 239.0), [(16, 2.0), (19, 2.0)]);
        assert_eq!(anims(&p, 240.0), [(19, 3.0)]);
        // a decided press ends its scene 2 frames later (test 73); a landed wide window and a late miss do not
        assert_eq!(p.ends(), Some(240.0));
        let mut wide = Prompt::new(Input::Press(Press {
            button: 8,
            frame: 139,
            width: 70,
            n: 3,
        }));
        wide.key(1, 141.0);
        assert_eq!((wide.result(), wide.ends()), (Some(true), None));
        let mut wide = Prompt::new(wide.input);
        wide.key(2, 141.0);
        assert_eq!((wide.result(), wide.ends()), (Some(false), Some(143.0)));
        let mut late = Prompt::new(wide.input);
        late.over(209.0);
        assert_eq!(late.ends(), None);
        // no press by the scene's end misses; the right key after the window misses
        let mut q = Prompt::new(p.input.clone());
        q.over(241.0);
        assert_eq!(q.result(), Some(false));
        let mut q = Prompt::new(p.input.clone());
        q.key(1, 242.0);
        assert_eq!(q.result(), Some(false));
        // the wide window: mashing after the landing press plays the hit (anim 20) again
        let mut w = Prompt::new(Input::Press(Press {
            button: 8,
            frame: 139,
            width: 70,
            n: 3,
        }));
        w.key(1, 150.0);
        w.key(0, 151.0);
        w.key(1, 160.0);
        w.key(1, 209.0);
        assert_eq!((w.result(), &w.hits[..]), (Some(true), &[150.0, 160.0][..]));
        assert_eq!(
            anims(&w, 161.0),
            [
                (4, 62.0),
                (11, 62.0),
                (16, 2.0),
                (20, 12.0),
                (20, 2.0),
                (21, 45.0)
            ]
        );
        // a sequence of 3 (n = 1, moved left 60): ○ landed on 5, then ✕ asked and □ pressed on 9
        let mut s = Prompt::new(Input::Sequence(vec![1, 2, 0]));
        s.key(1, 5.0);
        assert_eq!(s.result(), None);
        s.key(3, 9.0);
        assert_eq!(s.result(), Some(false));
        let it = prompt_items(&s, 10.0);
        assert!(it.iter().all(|i| i.at[0] == -60.0));
        assert_eq!(
            anims(&s, 10.0),
            [
                (22, 12.0),
                (23, 12.0),
                (24, 12.0),
                (30, 75.0 + 12.0),
                (31, 50.0 + 12.0),
                (34, 6.0),
                (39, 6.0),
                (45, 2.0)
            ]
        );
        // 失敗 15 frames after the miss, the slots play out (gone after 9 frames), then all hides after 34 frames
        assert_eq!(
            anims(&s, 30.0)[..4],
            [(22, 47.0), (23, 47.0), (24, 47.0), (34, 26.0)]
        );
        assert!(anims(&s, 30.0).contains(&(48, 7.0)));
        assert_eq!(anims(&s, 33.0)[0].0, 34);
        assert!(anims(&s, 57.0).contains(&(48, 34.0)));
        assert!(anims(&s, 58.0).is_empty());
        // the engine's own side 0 lands everything; its hits are known ahead, each icon shows until its own hit
        let l = Prompt::landed(Input::Sequence(vec![3, 3]));
        assert_eq!(l.result(), Some(true));
        assert_eq!(
            anims(&l, 35.0),
            [(22, 37.0), (23, 37.0), (31, 48.0), (35, 6.0), (40, 6.0)]
        );
        assert_eq!(Prompt::landed(p.input.clone()).hits, [240.0]);
        // tones (es_s_btl): press 1's hit 5, a wide hit 23 each time, a key miss 8, none for a miss at the end;
        // a sequence's hits 24, its miss 25, then 失敗 47 or 成功 46 15 frames later
        assert_eq!(p.sounds(), [(238.0, 5)]);
        assert_eq!(w.sounds(), [(150.0, 23), (160.0, 23)]);
        let mut q = Prompt::new(p.input.clone());
        q.key(0, 236.0);
        assert_eq!(q.sounds(), [(236.0, 8)]);
        let mut q = Prompt::new(p.input);
        q.over(241.0);
        assert!(q.sounds().is_empty());
        assert_eq!(s.sounds(), [(5.0, 24), (9.0, 25), (24.0, 47)]);
        assert_eq!(l.sounds(), [(30.0, 24), (40.0, 24), (55.0, 46)]);
    }
}
