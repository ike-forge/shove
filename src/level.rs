#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Pos {
    pub x: i32,
    pub y: i32,
}

impl Pos {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn step(self, dir: Dir) -> Self {
        let (dx, dy) = dir.delta();
        Self::new(self.x + dx, self.y + dy)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    pub const ALL: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

    pub fn delta(self) -> (i32, i32) {
        match self {
            Dir::Up => (0, -1),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }

    pub fn opposite(self) -> Self {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tile {
    /// Outside the walls.
    Void,
    Wall,
    Floor,
}

#[derive(Clone, Debug)]
pub struct Level {
    pub title: String,
    pub width: i32,
    pub height: i32,
    tiles: Vec<Tile>,
    goals: Vec<bool>,
    pub boxes: Vec<Pos>,
    pub player: Pos,
    /// Hash of the map, so saved progress survives reordering or renaming collections.
    pub id: u64,
}

impl Level {
    pub fn idx(&self, p: Pos) -> Option<usize> {
        (p.x >= 0 && p.y >= 0 && p.x < self.width && p.y < self.height)
            .then(|| (p.y * self.width + p.x) as usize)
    }

    pub fn tile(&self, p: Pos) -> Tile {
        self.idx(p).map_or(Tile::Void, |i| self.tiles[i])
    }

    pub fn is_floor(&self, p: Pos) -> bool {
        self.tile(p) == Tile::Floor
    }

    pub fn is_goal(&self, p: Pos) -> bool {
        self.idx(p).is_some_and(|i| self.goals[i])
    }

    pub fn cells(&self) -> impl Iterator<Item = Pos> + use<> {
        let (w, h) = (self.width, self.height);
        (0..h).flat_map(move |y| (0..w).map(move |x| Pos::new(x, y)))
    }

    fn from_rows(rows: &[&str], title: String) -> Result<Self, String> {
        let height = rows.len() as i32;
        let width = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0) as i32;
        let n = (width * height) as usize;
        let mut walls = vec![false; n];
        let mut goals = vec![false; n];
        let mut boxes = Vec::new();
        let mut player = None;

        for (y, row) in rows.iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                let p = Pos::new(x as i32, y as i32);
                let i = y * width as usize + x;
                match c {
                    '#' => walls[i] = true,
                    '.' => goals[i] = true,
                    '$' => boxes.push(p),
                    '*' => {
                        boxes.push(p);
                        goals[i] = true;
                    }
                    '@' | '+' => {
                        if player.replace(p).is_some() {
                            return Err("more than one player".into());
                        }
                        goals[i] = c == '+';
                    }
                    _ => {}
                }
            }
        }

        let player = player.ok_or("no player")?;
        let goal_count = goals.iter().filter(|&&g| g).count();
        if boxes.is_empty() || boxes.len() != goal_count {
            return Err(format!("{} boxes but {goal_count} goals", boxes.len()));
        }

        // Floor is whatever the player can reach ignoring boxes; the rest is void.
        let mut tiles = vec![Tile::Void; n];
        for (t, &w) in tiles.iter_mut().zip(&walls) {
            if w {
                *t = Tile::Wall;
            }
        }
        let mut stack = vec![player];
        while let Some(p) = stack.pop() {
            if p.x < 0 || p.y < 0 || p.x >= width || p.y >= height {
                return Err("not enclosed by walls".into());
            }
            let i = (p.y * width + p.x) as usize;
            if tiles[i] != Tile::Void {
                continue;
            }
            tiles[i] = Tile::Floor;
            stack.extend(Dir::ALL.map(|d| p.step(d)));
        }
        let reachable = |p: &Pos| tiles[(p.y * width + p.x) as usize] == Tile::Floor;
        if !boxes.iter().all(reachable) {
            return Err("box outside the walls".into());
        }

        Ok(Self {
            title,
            width,
            height,
            tiles,
            goals,
            boxes,
            player,
            id: fnv1a(rows.join("\n").as_bytes()),
        })
    }
}

fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |h, &b| {
        (h ^ b as u64).wrapping_mul(0x100000001b3)
    })
}

fn flush(
    levels: &mut Vec<Level>,
    rows: &mut Vec<&str>,
    title: &mut Option<String>,
) -> Result<(), String> {
    if rows.is_empty() {
        return Ok(());
    }
    let n = levels.len() + 1;
    let title = title.take().unwrap_or_else(|| format!("Level {n}"));
    let level = Level::from_rows(rows, title).map_err(|e| format!("level {n}: {e}"))?;
    levels.push(level);
    rows.clear();
    Ok(())
}

fn is_map_line(line: &str) -> bool {
    line.contains('#') && line.chars().all(|c| "#@+$*. -_".contains(c))
}

/// Parses an XSB collection: maps separated by non-map lines. A `;` comment or
/// `Title:` line next to a map names it.
pub fn parse_collection(src: &str) -> Result<Vec<Level>, String> {
    let mut levels: Vec<Level> = Vec::new();
    let mut rows: Vec<&str> = Vec::new();
    let mut pending_title: Option<String> = None;

    for line in src.lines() {
        let line = line.trim_end();
        if is_map_line(line) {
            rows.push(line);
            continue;
        }
        let was_in_map = !rows.is_empty();
        flush(&mut levels, &mut rows, &mut pending_title)?;
        let text = line.trim_start_matches(';').trim();
        if let Some(t) = text.strip_prefix("Title:") {
            if was_in_map {
                // Title after the map, as most XSB exports write it.
                if let Some(last) = levels.last_mut() {
                    last.title = t.trim().to_string();
                }
            } else {
                pending_title = Some(t.trim().to_string());
            }
        } else if !text.is_empty() {
            pending_title = Some(text.to_string());
        }
    }
    flush(&mut levels, &mut rows, &mut pending_title)?;

    if levels.is_empty() {
        return Err("no levels found".into());
    }
    Ok(levels)
}
