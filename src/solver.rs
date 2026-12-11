//! Push-optimal BFS, used by tests to prove bundled levels are solvable.

use std::collections::{HashSet, VecDeque};

use crate::level::{Dir, Level, Pos};

/// Cells a box can be pulled to from some goal; pushing a box anywhere else
/// makes the level unsolvable.
fn live_cells(level: &Level) -> HashSet<Pos> {
    let mut live: HashSet<Pos> = level.cells().filter(|&p| level.is_goal(p)).collect();
    let mut queue: VecDeque<Pos> = live.iter().copied().collect();
    while let Some(p) = queue.pop_front() {
        for d in Dir::ALL {
            let from = p.step(d);
            if level.is_floor(from) && level.is_floor(from.step(d)) && live.insert(from) {
                queue.push_back(from);
            }
        }
    }
    live
}

fn reachable(level: &Level, boxes: &[Pos], start: Pos) -> HashSet<Pos> {
    let mut seen = HashSet::from([start]);
    let mut stack = vec![start];
    while let Some(p) = stack.pop() {
        for d in Dir::ALL {
            let n = p.step(d);
            if level.is_floor(n) && !boxes.contains(&n) && seen.insert(n) {
                stack.push(n);
            }
        }
    }
    seen
}

/// Minimum pushes to solve, or None.
pub fn solve(level: &Level, max_states: usize) -> Option<usize> {
    let live = live_cells(level);
    let key = |boxes: &[Pos], player: Pos| {
        let area = reachable(level, boxes, player);
        let anchor = *area.iter().min_by_key(|p| (p.y, p.x)).unwrap();
        (boxes.to_vec(), anchor)
    };
    let mut start = level.boxes.clone();
    start.sort_by_key(|p| (p.y, p.x));
    let mut seen = HashSet::from([key(&start, level.player)]);
    let mut queue = VecDeque::from([(start, level.player, 0)]);

    while let Some((boxes, player, pushes)) = queue.pop_front() {
        if boxes.iter().all(|&b| level.is_goal(b)) {
            return Some(pushes);
        }
        if seen.len() > max_states {
            return None;
        }
        let area = reachable(level, &boxes, player);
        for (i, &b) in boxes.iter().enumerate() {
            for d in Dir::ALL {
                let target = b.step(d);
                if !area.contains(&b.step(d.opposite()))
                    || !live.contains(&target)
                    || boxes.contains(&target)
                {
                    continue;
                }
                let mut next = boxes.clone();
                next[i] = target;
                next.sort_by_key(|p| (p.y, p.x));
                if seen.insert(key(&next, b)) {
                    queue.push_back((next, b, pushes + 1));
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use crate::level::parse_collection;

    #[test]
    fn bundled_levels_are_solvable() {
        let levels = parse_collection(crate::BUNDLED).unwrap();
        for (i, level) in levels.iter().enumerate() {
            let pushes = super::solve(level, 2_000_000);
            eprintln!("{:>2} {:<20} {pushes:?}", i + 1, level.title);
            assert!(
                pushes.is_some(),
                "level {} ({}) unsolvable",
                i + 1,
                level.title
            );
        }
    }
}
