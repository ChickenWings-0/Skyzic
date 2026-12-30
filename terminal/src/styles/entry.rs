//! How the words of a line come in. Every line is dealt a scenario from a
//! shuffled deck, and a scenario gives each word its own way in.

use crate::renderer::hash2;

/// Time a word is on its way.
pub const FLY_SECS: f32 = 0.34;
/// It lands this long after its first letter is due.
const LATE: f32 = 0.05;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Move {
    /// Letter by letter, stamped down from close to the eye.
    Slam,
    Right,
    Left,
    /// In from above, and up from below.
    Drop,
    Rise,
    /// From a point far behind the picture, up to the front.
    Depth,
    Spin,
}

const MOVES: [Move; 7] = [Move::Slam, Move::Right, Move::Left, Move::Drop, Move::Rise, Move::Depth, Move::Spin];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Plan {
    Plain,
    /// Any move for any word, never the same twice running.
    Mix,
    /// Right, left, right, left.
    Sides,
    /// Each row from the other side.
    Rows,
    /// Both halves of the line meet in the middle.
    Split,
    Depth,
    /// From above and below in turn.
    Rain,
    Whirl,
    /// Plain, until the last word makes an entrance.
    Finale,
}

const DECK: [Plan; 12] = [
    Plan::Plain, Plan::Mix, Plan::Mix, Plan::Mix, Plan::Mix, Plan::Sides,
    Plan::Rows, Plan::Split, Plan::Depth, Plan::Rain, Plan::Whirl, Plan::Finale,
];

/// Deals scenarios. All of them come up before the deck is shuffled again, and
/// none comes twice in a row.
pub struct Dealer {
    nonce: i32,
    dealt: i32,
    deck: Vec<Plan>,
    last: Option<Plan>,
}

impl Dealer {
    /// Different on every start.
    pub fn new() -> Self {
        Self::seeded(super::dice())
    }

    fn seeded(nonce: i32) -> Self {
        Self { nonce, dealt: 0, deck: Vec::new(), last: None }
    }

    /// The next scenario, and a seed for its details.
    pub fn deal(&mut self) -> (Plan, i32) {
        self.dealt += 1;
        if self.deck.is_empty() {
            self.deck = DECK.to_vec();
        }
        let seed = self.nonce + self.dealt * 7919;
        let fresh: Vec<usize> = (0..self.deck.len()).filter(|i| Some(self.deck[*i]) != self.last).collect();
        // Only repeats left: put them back into a new deck.
        if fresh.is_empty() {
            self.deck.extend(DECK.iter().filter(|p| Some(**p) != self.last));
            self.dealt -= 1;
            return self.deal();
        }
        let plan = self.deck.swap_remove(fresh[(hash2(seed, 1) * fresh.len() as f32) as usize % fresh.len()]);
        self.last = Some(plan);
        (plan, seed)
    }
}

impl Plan {
    /// The move of every word. `rows` holds the row each word stands in.
    pub fn moves(self, rows: &[usize], seed: i32) -> Vec<Move> {
        let n = rows.len();
        let r = |i: usize, k: i32| hash2(seed + i as i32 * 131, k);
        let flip = r(0, 2) > 0.5;
        let either = |a: Move, b: Move, first: bool| if first != flip { a } else { b };
        let mut out: Vec<Move> = Vec::with_capacity(n);
        for i in 0..n {
            out.push(match self {
                Plan::Plain => Move::Slam,
                Plan::Sides => either(Move::Right, Move::Left, i % 2 == 0),
                Plan::Rows => either(Move::Right, Move::Left, rows[i].is_multiple_of(2)),
                Plan::Split => if i < n.div_ceil(2) { Move::Left } else { Move::Right },
                Plan::Depth => Move::Depth,
                Plan::Rain => either(Move::Drop, Move::Rise, i % 2 == 0),
                Plan::Whirl => either(Move::Spin, Move::Depth, i % 2 == 0),
                Plan::Finale if i + 1 < n => Move::Slam,
                Plan::Finale => [Move::Depth, Move::Spin, Move::Drop, Move::Right][(r(i, 3) * 4.0) as usize % 4],
                Plan::Mix => {
                    let rest: Vec<Move> = MOVES.into_iter().filter(|m| out.last() != Some(m)).collect();
                    rest[(r(i, 4) * rest.len() as f32) as usize % rest.len()]
                }
            });
        }
        out
    }
}

/// Room around a word, in pixels, to start from outside the picture.
pub struct Room {
    pub left: f32,
    pub right: f32,
    pub above: f32,
    pub below: f32,
    /// From the word's middle to the point far behind.
    pub far: (f32, f32),
    pub height: f32,
}

/// Where a word is: an offset, a size and a turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub dx: f32,
    pub dy: f32,
    pub k: f32,
    pub angle: f32,
}

impl Move {
    /// How far along a word is, `since` seconds after its first letter is due:
    /// below 0 it has yet to start, from 1 on it has landed.
    pub fn progress(since: f32) -> f32 {
        (since - LATE) / FLY_SECS + 1.0
    }

    pub fn pose(self, u: f32, room: &Room) -> Pose {
        let still = Pose { dx: 0.0, dy: 0.0, k: 1.0, angle: 0.0 };
        let to_go = (1.0 - u).clamp(0.0, 1.0);
        // Straight moves come in fast, then rock once where they stop.
        let slide = to_go.powf(1.7);
        let t = (u - 1.0).max(0.0) * FLY_SECS;
        let rock = if u >= 1.0 { room.height * 0.022 * (-t * 15.0).exp() * (t * 42.0).sin() } else { 0.0 };
        match self {
            Move::Slam => still,
            Move::Right => Pose { dx: room.right * slide - rock, ..still },
            Move::Left => Pose { dx: -room.left * slide + rock, ..still },
            Move::Drop => Pose { dy: -room.above * slide + rock, ..still },
            Move::Rise => Pose { dy: room.below * slide - rock, ..still },
            Move::Depth if u < 1.0 => {
                // Slow while far away, then past the eye and back.
                let near = (u / 0.72).clamp(0.0, 1.0).powf(2.2);
                let k = if u < 0.72 { 0.05 + 1.35 * near } else { 1.0 + 0.40 * (to_go / 0.28).powi(2) };
                Pose { dx: room.far.0 * (1.0 - near), dy: room.far.1 * (1.0 - near), k, angle: 0.0 }
            }
            Move::Spin if u < 1.0 => Pose { k: 1.0 + 1.5 * to_go.powf(1.5), angle: -3.6 * to_go.powf(1.6), ..still },
            Move::Depth | Move::Spin => still,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scenarios_never_repeat_back_to_back() {
        for nonce in 0..30 {
            let mut d = Dealer::seeded(nonce * 9973);
            let plans: Vec<Plan> = (0..120).map(|_| d.deal().0).collect();
            assert!(plans.windows(2).all(|p| p[0] != p[1]));
            for p in DECK {
                assert!(plans[..30].contains(&p), "{p:?} is missing from the first 30 lines");
            }
        }
        let first: Vec<_> = (0..20).map(|n| Dealer::seeded(n * 7).deal().0).collect();
        assert!(first.iter().any(|p| *p != first[0]), "every start is different");
    }

    #[test]
    fn mixed_lines_use_every_move_and_never_twice_running() {
        let mut seen = Vec::new();
        for seed in 0..60 {
            let m = Plan::Mix.moves(&[0, 0, 0, 1, 1, 1], seed * 7919);
            assert!(m.windows(2).all(|m| m[0] != m[1]));
            seen.extend(m);
        }
        assert!(MOVES.iter().all(|m| seen.contains(m)));
        assert_ne!(Plan::Mix.moves(&[0; 6], 1), Plan::Mix.moves(&[0; 6], 2));
    }

    #[test]
    fn words_start_outside_and_end_in_place() {
        let room = Room { left: 300.0, right: 280.0, above: 90.0, below: 150.0, far: (80.0, 10.0), height: 200.0 };
        assert_eq!(Move::Right.pose(0.0, &room).dx, 280.0);
        assert_eq!(Move::Left.pose(0.0, &room).dx, -300.0);
        assert_eq!(Move::Drop.pose(0.0, &room).dy, -90.0);
        assert_eq!(Move::Rise.pose(0.0, &room).dy, 150.0);
        assert!(Move::Depth.pose(0.0, &room).k < 0.1);
        for m in MOVES {
            let p = m.pose(4.0, &room);
            assert!(p.dx.abs() < 0.5 && p.dy.abs() < 0.5 && p.k == 1.0 && p.angle == 0.0, "{m:?} ends at {p:?}");
        }
        // On time: in place a moment after the voice starts, not before.
        assert!(Move::progress(-0.4) < 0.0 && Move::progress(0.0) < 1.0 && Move::progress(0.06) >= 1.0);
    }
}
