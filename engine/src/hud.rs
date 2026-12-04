//! The battle screen (docs/battle-screen.md): the bar, both gauges, the bar-tip icon and side 0's hand, as sprite
//! animations of the game's own HUD files at the frames the HUD widgets set. Side 0 is the player's side.
//! shortcut: the round titles, the button prompts, the matchup banner and the name plates are not
//! drawn; values jump to their new value at a scene's start instead of easing in

/// The bar strip and combo counter (ID13707), the gauges (ID13713), the hand cards (ID13711).
const BAR: u32 = 13707;
const GAUGES: u32 = 13713;
const CARDS: u32 = 13711;
/// Not a file: where the subtitle (the playing line's text) is drawn among the sprites.
pub const SUBTITLE: u32 = 0;
/// Not a file: the front card's text, a column whose centre line's top is at `at`.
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

/// What the screen shows: the meters, side 0's battle character, side 0's hand while it chooses (each card's
/// type and the cursor), and `t`, frames since the HUD appeared (for its looping animations).
pub struct View {
    pub meters: Meters,
    pub chr: usize,
    pub hand: Option<([Option<i16>; 3], usize)>,
    /// whether a line's text is shown
    pub subtitle: bool,
    pub t: f32,
}

/// One sprite: file (`.ama` ID; its `.amt` is the next ID), animation, frame, and a screen offset.
#[derive(Debug, PartialEq)]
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

/// A loop over frames s..e−1 (FUN_0006bb64), `t` frames in.
fn looped(t: f32, s: f32, e: f32) -> f32 {
    s + t.rem_euclid(e - s).floor()
}

/// The files `items` asks `anchor` about.
pub fn anchors(v: &View) -> Vec<u32> {
    let cards = if v.hand.is_some() { CARDS } else { 0 };
    [ICONS[v.chr], cards]
        .into_iter()
        .filter(|&i| i != 0)
        .collect()
}

/// The screen's sprites in drawing order (the HUD manager's draw list, FUN_0006a7d4: gauges, bar, cards, icon).
/// `anchor` gives the position at a frame of an animation's root, or of its node with a segment id (the bar-tip
/// icon sits on its anim 0's root, the card text on the front card's node).
pub fn items(v: &View, anchor: impl Fn(u32, usize, f32, Option<u32>) -> [f32; 2]) -> Vec<Item> {
    let mut out = vec![];
    // FUN_00073d4c: a ring per half; at 1000 the full glow loops and the player's label gives way to the △ glow
    for (side, &g) in v.meters.gauge.iter().enumerate() {
        let base = 3 * side;
        match g {
            ..500 => out.push(item(GAUGES, base, (g.max(0) * 180 / 500) as f32)),
            500..1000 => {
                // shortcut: ring 1 keeps the frame of the last value under 500 the gauge passed (it rises by 10 a
                // frame); 499 is used
                out.push(item(GAUGES, base, (499 * 180 / 500) as f32));
                let f = ((g * 180 - 90000) / 500) as f32 + 1.0;
                out.push(item(GAUGES, base + 1, f.min(180.0)));
            }
            _ => out.push(item(GAUGES, base + 2, looped(v.t, 20.0, 109.0))),
        }
        // labels: anim 10 the player's (frame 0 壹), anim 11 the other's (frame 2 敵, a CPU)
        match (side, g >= 1000) {
            (0, true) => out.push(item(GAUGES, 12, looped(v.t, 0.0, 10.0))),
            (0, false) => out.push(item(GAUGES, 10, 0.0)),
            _ => out.push(item(GAUGES, 11, 2.0)),
        }
    }
    // FUN_0006f2e4: the strip (anim 0) and its fill (anim 1), frame (v + 1000) * 200 / 2000
    let bar = ((v.meters.bar.clamp(-1000, 1000) + 1000) / 10) as f32;
    out.push(item(BAR, 0, 0.0));
    out.push(item(BAR, 1, bar));
    if v.subtitle {
        out.push(item(SUBTITLE, 0, 0.0));
    }
    // the hand while choosing: the stack (anim 0's idle loop 10..19), the cursor and the front card's type icon
    if let Some((kinds, cursor)) = v.hand {
        let f = looped(v.t, 10.0, 20.0);
        out.push(item(CARDS, 0, f));
        out.push(item(CARDS, 1, 10.0));
        if let Some(k @ 0..=2) = kinds[cursor] {
            out.push(item(CARDS, 10 + 6 * k as usize, 10.0));
        }
        // FUN_00075444: the front card's text, top-aligned and centred 100 above node 3 of anim 0 (FUN_00079134)
        let [x, y] = anchor(CARDS, 0, f, Some(3));
        out.push(Item {
            at: [x, y - 100.0],
            ..item(CARD_TEXT, 0, 0.0)
        });
    }
    // the bar-tip icon: anims 1.. drawn at anim 0's node, which the bar's frame moves (FUN_0006eccc)
    let icon = ICONS[v.chr];
    if icon != 0 {
        let at = anchor(icon, 0, bar, None);
        out.push(Item {
            at,
            ..item(icon, 1, looped(v.t, 0.0, 16.0))
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meters_pick_frames() {
        let view = |bar, gauge| View {
            meters: Meters { bar, gauge },
            chr: 0,
            hand: None,
            subtitle: false,
            t: 0.0,
        };
        let it = items(&view(0, [104, 500]), |_, _, _, _| [240.0, 15.0]);
        // 104: ring 1 at 37; 500: ring 1 full, ring 2 at frame 1; the bar at its middle frame 100
        assert_eq!(it[0], item(GAUGES, 0, 37.0));
        assert_eq!(it[3], item(GAUGES, 4, 1.0));
        assert_eq!(it[6], item(BAR, 1, 100.0));
        assert_eq!(it.last().unwrap().at, [240.0, 15.0]);
        // a full gauge loops its glow; the player's label becomes the △ glow
        let it = items(&view(-1000, [1000, 0]), |_, _, _, _| [0.0; 2]);
        assert_eq!(it[0], item(GAUGES, 2, 20.0));
        assert_eq!(it[1], item(GAUGES, 12, 0.0));
        assert_eq!(it[5], item(BAR, 1, 0.0));
    }

    #[test]
    fn card_text_sits_above_the_front_cards_node() {
        let v = View {
            meters: Meters::default(),
            chr: 9,
            hand: Some(([Some(0), None, None], 0)),
            subtitle: false,
            t: 0.0,
        };
        let it = items(&v, |id, _, _, node| match (id, node) {
            (CARDS, Some(3)) => [200.0, 250.0],
            _ => [0.0; 2],
        });
        let card = it.iter().find(|i| i.file == CARD_TEXT).unwrap();
        assert_eq!(card.at, [200.0, 150.0]);
    }
}
