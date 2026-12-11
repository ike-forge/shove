mod app;
mod game;
mod level;
mod progress;
mod render;
#[cfg(test)]
mod solver;
mod sprites;

use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyEventKind};

const BUNDLED: &str = include_str!("../assets/levels.xsb");
const FRAME: Duration = Duration::from_millis(16);

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") || args.len() > 1 {
        println!("usage: shove [levels.xsb]");
        return ExitCode::SUCCESS;
    }

    let (name, src) = match args.first() {
        Some(path) => match std::fs::read_to_string(path) {
            Ok(src) => {
                let stem = Path::new(path)
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned());
                (stem.unwrap_or_else(|| path.clone()), src)
            }
            Err(e) => {
                eprintln!("shove: {path}: {e}");
                return ExitCode::FAILURE;
            }
        },
        None => ("Shove".to_string(), BUNDLED.to_string()),
    };

    let levels = match level::parse_collection(&src) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("shove: {e}");
            return ExitCode::FAILURE;
        }
    };
    let sets = match sprites::load() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("shove: {e}");
            return ExitCode::FAILURE;
        }
    };

    let mut app = app::App::new(name, levels, sets);
    let mut terminal = ratatui::init();
    let result = run(&mut terminal, &mut app);
    ratatui::restore();
    if let Err(e) = result {
        eprintln!("shove: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn run(terminal: &mut ratatui::DefaultTerminal, app: &mut app::App) -> std::io::Result<()> {
    while !app.quit {
        let now = Instant::now();
        app.tick(now);
        terminal.draw(|f| app.render(f, now))?;

        // Block while idle; poll at frame rate only while something moves.
        let timeout = if app.animating() {
            FRAME
        } else {
            Duration::from_secs(3600)
        };
        if !event::poll(timeout)? {
            continue;
        }
        loop {
            if let Event::Key(key) = event::read()?
                && key.kind == KeyEventKind::Press
            {
                app.on_key(key, Instant::now());
            }
            if !event::poll(Duration::ZERO)? {
                break;
            }
        }
    }
    Ok(())
}
