use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Copy)]
pub struct Best {
    pub moves: u32,
    pub pushes: u32,
}

/// Best scores keyed by level id, one `id moves pushes` line per level.
pub struct Progress {
    path: Option<PathBuf>,
    best: HashMap<u64, Best>,
}

fn default_path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))?;
    Some(base.join("shove/progress.txt"))
}

impl Progress {
    pub fn load() -> Self {
        let path = default_path();
        let text = path
            .as_ref()
            .and_then(|p| fs::read_to_string(p).ok())
            .unwrap_or_default();
        let best = text
            .lines()
            .filter_map(|line| {
                let mut f = line.split_whitespace();
                let id = u64::from_str_radix(f.next()?, 16).ok()?;
                let moves = f.next()?.parse().ok()?;
                let pushes = f.next()?.parse().ok()?;
                Some((id, Best { moves, pushes }))
            })
            .collect();
        Self { path, best }
    }

    pub fn get(&self, id: u64) -> Option<Best> {
        self.best.get(&id).copied()
    }

    /// Keeps the fewest-moves solution. Save failures are ignored: losing
    /// progress beats crashing mid-game.
    pub fn record(&mut self, id: u64, score: Best) {
        if self.get(id).is_some_and(|b| b.moves <= score.moves) {
            return;
        }
        self.best.insert(id, score);
        let Some(path) = &self.path else { return };
        let mut lines: Vec<String> = self
            .best
            .iter()
            .map(|(id, b)| format!("{id:016x} {} {}", b.moves, b.pushes))
            .collect();
        lines.sort();
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let _ = fs::write(path, lines.join("\n") + "\n");
    }
}
