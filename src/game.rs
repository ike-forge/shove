use std::time::{Duration, Instant};

use crate::level::{Dir, Level, Pos};

pub const STEP_TIME: Duration = Duration::from_millis(90);

pub struct Anim {
    pub start: Instant,
    pub player_from: Pos,
    pub box_move: Option<(Pos, Pos)>,
}

#[derive(Clone, Copy)]
struct Step {
    dir: Dir,
    pushed: bool,
}

pub struct Game {
    pub level: Level,
    boxes: Vec<bool>,
    pub player: Pos,
    pub facing_left: bool,
    pub moves: u32,
    pub pushes: u32,
    pub anim: Option<Anim>,
    history: Vec<Step>,
    redo: Vec<Step>,
}

impl Game {
    pub fn new(level: Level) -> Self {
        let mut boxes = vec![false; (level.width * level.height) as usize];
        for &b in &level.boxes {
            boxes[level.idx(b).unwrap()] = true;
        }
        Self {
            player: level.player,
            level,
            boxes,
            facing_left: false,
            moves: 0,
            pushes: 0,
            anim: None,
            history: Vec::new(),
            redo: Vec::new(),
        }
    }

    pub fn restart(&mut self) {
        *self = Self::new(self.level.clone());
    }

    pub fn has_box(&self, p: Pos) -> bool {
        self.level.idx(p).is_some_and(|i| self.boxes[i])
    }

    fn set_box(&mut self, p: Pos, on: bool) {
        let i = self.level.idx(p).unwrap();
        self.boxes[i] = on;
    }

    pub fn boxes(&self) -> impl Iterator<Item = Pos> + '_ {
        self.level.cells().filter(|&p| self.has_box(p))
    }

    pub fn is_solved(&self) -> bool {
        self.boxes().all(|p| self.level.is_goal(p))
    }

    /// Returns the step if the move is legal, without applying it.
    fn plan(&self, dir: Dir) -> Option<Step> {
        let next = self.player.step(dir);
        if !self.level.is_floor(next) {
            return None;
        }
        let pushed = self.has_box(next);
        if pushed {
            let beyond = next.step(dir);
            if !self.level.is_floor(beyond) || self.has_box(beyond) {
                return None;
            }
        }
        Some(Step { dir, pushed })
    }

    fn apply(&mut self, step: Step, now: Instant) {
        let from = self.player;
        let next = from.step(step.dir);
        let box_move = step.pushed.then(|| {
            let beyond = next.step(step.dir);
            self.set_box(next, false);
            self.set_box(beyond, true);
            (next, beyond)
        });
        self.player = next;
        self.moves += 1;
        self.pushes += step.pushed as u32;
        match step.dir {
            Dir::Left => self.facing_left = true,
            Dir::Right => self.facing_left = false,
            _ => {}
        }
        self.history.push(step);
        self.anim = Some(Anim {
            start: now,
            player_from: from,
            box_move,
        });
    }

    pub fn try_move(&mut self, dir: Dir, now: Instant) -> bool {
        let Some(step) = self.plan(dir) else {
            return false;
        };
        self.redo.clear();
        self.apply(step, now);
        true
    }

    pub fn undo(&mut self) {
        let Some(step) = self.history.pop() else {
            return;
        };
        let back = self.player.step(step.dir.opposite());
        if step.pushed {
            self.set_box(self.player.step(step.dir), false);
            self.set_box(self.player, true);
            self.pushes -= 1;
        }
        self.player = back;
        self.moves -= 1;
        self.anim = None;
        self.redo.push(step);
    }

    pub fn redo(&mut self, now: Instant) {
        if let Some(step) = self.redo.pop() {
            self.apply(step, now);
        }
    }

    /// Animation progress in 0..1, or None when idle.
    pub fn anim_t(&self, now: Instant) -> Option<f32> {
        let a = self.anim.as_ref()?;
        let t = now.duration_since(a.start).as_secs_f32() / STEP_TIME.as_secs_f32();
        (t < 1.0).then_some(t)
    }

    /// Clears a finished animation; true if the game is idle afterwards.
    pub fn settle(&mut self, now: Instant) -> bool {
        if self.anim.is_some() && self.anim_t(now).is_none() {
            self.anim = None;
        }
        self.anim.is_none()
    }
}
