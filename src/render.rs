use std::time::Instant;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::widgets::Widget;

use crate::game::Game;
use crate::level::{Pos, Tile};
use crate::sprites::{Rgb, Sprite, SpriteSet, VOID};

pub fn color(c: Rgb) -> Color {
    Color::Rgb(c[0], c[1], c[2])
}

struct Canvas {
    w: usize,
    h: usize,
    px: Vec<Rgb>,
}

impl Canvas {
    fn blit(&mut self, sprite: &Sprite, x: i32, y: i32) {
        let n = sprite.size;
        for sy in 0..n {
            for sx in 0..n {
                let (cx, cy) = (x + sx as i32, y + sy as i32);
                if cx < 0 || cy < 0 || cx as usize >= self.w || cy as usize >= self.h {
                    continue;
                }
                if let Some(c) = sprite.get(sx, sy) {
                    self.px[cy as usize * self.w + cx as usize] = c;
                }
            }
        }
    }
}

/// Largest sprite set whose tiles fit the level into `area`. Each cell holds
/// two vertical pixels, so a tile of N pixels is N columns by N/2 rows.
pub fn pick_set<'a>(sets: &'a [SpriteSet], game: &Game, area: Rect) -> Option<&'a SpriteSet> {
    let (w, h) = (game.level.width as usize, game.level.height as usize);
    sets.iter()
        .find(|s| w * s.size <= area.width as usize && h * s.size / 2 <= area.height as usize)
}

pub struct Board<'a> {
    pub game: &'a Game,
    pub set: &'a SpriteSet,
    pub now: Instant,
}

impl Widget for Board<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let (game, set) = (self.game, self.set);
        let level = &game.level;
        let t = set.size as i32;
        let mut canvas = Canvas {
            w: level.width as usize * set.size,
            h: level.height as usize * set.size,
            px: vec![VOID; (level.width * level.height) as usize * set.size * set.size],
        };

        for p in level.cells() {
            let (x, y) = (p.x * t, p.y * t);
            match level.tile(p) {
                Tile::Wall => canvas.blit(&set.wall, x, y),
                Tile::Floor => {
                    canvas.blit(&set.floor, x, y);
                    if level.is_goal(p) {
                        canvas.blit(&set.goal, x, y);
                    }
                }
                Tile::Void => {}
            }
        }

        let anim = game.anim.as_ref().zip(game.anim_t(self.now));
        let at = |from: Pos, to: Pos, k: f32| {
            let lerp = |a: i32, b: i32| a * t + (((b - a) * t) as f32 * k).round() as i32;
            (lerp(from.x, to.x), lerp(from.y, to.y))
        };

        for b in game.boxes() {
            let (from, k) = match anim {
                Some((a, k)) => match a.box_move {
                    Some((from, to)) if to == b => (from, k),
                    _ => (b, 0.0),
                },
                None => (b, 0.0),
            };
            // A sliding crate changes colour halfway between tiles.
            let shown = if k < 0.5 { from } else { b };
            let sprite = if level.is_goal(shown) {
                &set.crate_on_goal
            } else {
                &set.crate_
            };
            let (x, y) = at(from, b, k);
            canvas.blit(sprite, x, y);
        }

        let (from, k) = anim.map_or((game.player, 0.0), |(a, k)| (a.player_from, k));
        let (x, y) = at(from, game.player, k);
        let player = if game.facing_left {
            &set.player_left
        } else {
            &set.player_right
        };
        canvas.blit(player, x, y);

        let cols = canvas.w as u16;
        let rows = (canvas.h / 2) as u16;
        let x0 = area.x + area.width.saturating_sub(cols) / 2;
        let y0 = area.y + area.height.saturating_sub(rows) / 2;
        for cy in 0..rows {
            for cx in 0..cols {
                let top = canvas.px[(cy as usize * 2) * canvas.w + cx as usize];
                let bottom = canvas.px[(cy as usize * 2 + 1) * canvas.w + cx as usize];
                if let Some(cell) = buf.cell_mut((x0 + cx, y0 + cy)) {
                    cell.set_char('▀').set_fg(color(top)).set_bg(color(bottom));
                }
            }
        }
    }
}
