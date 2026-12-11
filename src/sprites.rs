use std::collections::HashMap;

pub type Rgb = [u8; 3];

/// Side length sprites are authored at.
pub const SRC: usize = 16;
/// Tile sizes in pixels, largest first. Downscales must divide SRC evenly.
pub const SIZES: [usize; 4] = [32, 16, 8, 4];

pub const VOID: Rgb = [0x14, 0x14, 0x1a];

#[derive(Clone)]
pub struct Sprite {
    pub size: usize,
    px: Vec<Option<Rgb>>,
}

impl Sprite {
    pub fn parse(src: &str) -> Result<Self, String> {
        let mut palette = HashMap::new();
        let mut rows = Vec::new();
        for line in src.lines().map(str::trim) {
            if line.is_empty() || line.starts_with(';') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let mut k = k.trim().chars();
                let (Some(key), None) = (k.next(), k.next()) else {
                    return Err(format!("palette key must be one char: {line}"));
                };
                palette.insert(key, parse_hex(v.trim())?);
            } else {
                rows.push(line);
            }
        }
        if rows.len() != SRC || rows.iter().any(|r| r.chars().count() != SRC) {
            return Err(format!("expected {SRC}x{SRC} pixels"));
        }
        let px = rows
            .iter()
            .flat_map(|r| r.chars())
            .map(|c| match c {
                '.' => Ok(None),
                c => palette
                    .get(&c)
                    .copied()
                    .map(Some)
                    .ok_or(format!("'{c}' not in palette")),
            })
            .collect::<Result<_, _>>()?;
        Ok(Self { size: SRC, px })
    }

    pub fn get(&self, x: usize, y: usize) -> Option<Rgb> {
        self.px[y * self.size + x]
    }

    pub fn mirrored(&self) -> Self {
        let n = self.size;
        let px = (0..n * n).map(|i| self.get(n - 1 - i % n, i / n)).collect();
        Self { size: n, px }
    }

    /// Nearest-neighbour upscale, box-filter downscale. A downscaled pixel is
    /// opaque when at least half its source block is.
    pub fn scaled(&self, size: usize) -> Self {
        let n = self.size;
        let px = if size >= n {
            let f = size / n;
            (0..size * size)
                .map(|i| self.get(i % size / f, i / size / f))
                .collect()
        } else {
            let f = n / size;
            (0..size * size)
                .map(|i| {
                    let (bx, by) = (i % size * f, i / size * f);
                    let block: Vec<Rgb> = (0..f * f)
                        .filter_map(|j| self.get(bx + j % f, by + j / f))
                        .collect();
                    (block.len() * 2 >= f * f).then(|| average(&block))
                })
                .collect()
        };
        Self { size, px }
    }
}

fn average(colors: &[Rgb]) -> Rgb {
    let mut sum = [0u32; 3];
    for c in colors {
        for k in 0..3 {
            sum[k] += c[k] as u32;
        }
    }
    sum.map(|s| (s / colors.len() as u32) as u8)
}

fn parse_hex(s: &str) -> Result<Rgb, String> {
    let h = s.strip_prefix('#').unwrap_or(s);
    let byte = |i: usize| h.get(i..i + 2).and_then(|b| u8::from_str_radix(b, 16).ok());
    match (h.len(), byte(0), byte(2), byte(4)) {
        (6, Some(r), Some(g), Some(b)) => Ok([r, g, b]),
        _ => Err(format!("bad colour: {s}")),
    }
}

pub struct SpriteSet {
    pub size: usize,
    pub floor: Sprite,
    pub wall: Sprite,
    pub goal: Sprite,
    pub crate_: Sprite,
    pub crate_on_goal: Sprite,
    pub player_right: Sprite,
    pub player_left: Sprite,
}

const SOURCES: [(&str, &str); 6] = [
    ("floor", include_str!("../assets/sprites/floor.txt")),
    ("wall", include_str!("../assets/sprites/wall.txt")),
    ("goal", include_str!("../assets/sprites/goal.txt")),
    ("box", include_str!("../assets/sprites/box.txt")),
    (
        "box_on_goal",
        include_str!("../assets/sprites/box_on_goal.txt"),
    ),
    ("player", include_str!("../assets/sprites/player.txt")),
];

/// One set per entry in SIZES.
pub fn load() -> Result<Vec<SpriteSet>, String> {
    let base: Vec<Sprite> = SOURCES
        .iter()
        .map(|(name, src)| Sprite::parse(src).map_err(|e| format!("sprite {name}: {e}")))
        .collect::<Result<_, _>>()?;
    Ok(SIZES
        .iter()
        .map(|&size| {
            let s = |i: usize| base[i].scaled(size);
            SpriteSet {
                size,
                floor: s(0),
                wall: s(1),
                goal: s(2),
                crate_: s(3),
                crate_on_goal: s(4),
                player_left: s(5).mirrored(),
                player_right: s(5),
            }
        })
        .collect())
}

#[cfg(test)]
mod tests {
    #[test]
    fn bundled_sprites_parse() {
        super::load().unwrap();
    }
}
