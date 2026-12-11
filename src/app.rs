use std::time::Instant;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, List, ListItem, ListState, Paragraph};

use crate::game::Game;
use crate::level::{Dir, Level};
use crate::progress::{Best, Progress};
use crate::render::{Board, color, pick_set};
use crate::sprites::{SpriteSet, VOID};

const ACCENT: Color = Color::Rgb(0xf0, 0xcc, 0x4a);
const DIM: Color = Color::Rgb(0x80, 0x80, 0x90);
const TEXT: Color = Color::Rgb(0xd8, 0xd8, 0xe0);

enum Screen {
    Menu,
    Play,
}

pub struct App {
    collection: String,
    levels: Vec<Level>,
    sets: Vec<SpriteSet>,
    progress: Progress,
    screen: Screen,
    menu: ListState,
    current: usize,
    game: Game,
    /// One buffered move, so held keys chain steps without waiting for idle.
    queued: Option<Dir>,
    won: bool,
    pub quit: bool,
}

impl App {
    pub fn new(collection: String, levels: Vec<Level>, sets: Vec<SpriteSet>) -> Self {
        let progress = Progress::load();
        let first_unsolved = levels
            .iter()
            .position(|l| progress.get(l.id).is_none())
            .unwrap_or(0);
        Self {
            collection,
            game: Game::new(levels[first_unsolved].clone()),
            levels,
            sets,
            progress,
            screen: Screen::Menu,
            menu: ListState::default().with_selected(Some(first_unsolved)),
            current: first_unsolved,
            queued: None,
            won: false,
            quit: false,
        }
    }

    pub fn animating(&self) -> bool {
        self.game.anim.is_some() || self.queued.is_some()
    }

    fn start(&mut self, index: usize) {
        self.current = index;
        self.menu.select(Some(index));
        self.game = Game::new(self.levels[index].clone());
        self.queued = None;
        self.won = false;
        self.screen = Screen::Play;
    }

    pub fn tick(&mut self, now: Instant) {
        if !self.game.settle(now) {
            return;
        }
        if let Some(dir) = self.queued.take() {
            self.game.try_move(dir, now);
            return;
        }
        let solved = self.game.is_solved();
        if solved && !self.won {
            let score = Best {
                moves: self.game.moves,
                pushes: self.game.pushes,
            };
            self.progress.record(self.game.level.id, score);
        }
        self.won = solved;
    }

    pub fn on_key(&mut self, key: KeyEvent, now: Instant) {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.quit = true;
            return;
        }
        match self.screen {
            Screen::Menu => self.menu_key(key.code),
            Screen::Play => self.play_key(key.code, now),
        }
    }

    fn menu_key(&mut self, code: KeyCode) {
        let last = self.levels.len() - 1;
        let sel = self.menu.selected().unwrap_or(0);
        match code {
            KeyCode::Up | KeyCode::Char('k' | 'w') => self.menu.select(Some(sel.saturating_sub(1))),
            KeyCode::Down | KeyCode::Char('j' | 's') => self.menu.select(Some((sel + 1).min(last))),
            KeyCode::PageUp => self.menu.select(Some(sel.saturating_sub(10))),
            KeyCode::PageDown => self.menu.select(Some((sel + 10).min(last))),
            KeyCode::Home => self.menu.select(Some(0)),
            KeyCode::End => self.menu.select(Some(last)),
            KeyCode::Enter | KeyCode::Char(' ') => self.start(sel),
            KeyCode::Esc | KeyCode::Char('q') => self.quit = true,
            _ => {}
        }
    }

    fn play_key(&mut self, code: KeyCode, now: Instant) {
        let dir = match code {
            KeyCode::Up | KeyCode::Char('w' | 'k') => Some(Dir::Up),
            KeyCode::Down | KeyCode::Char('s' | 'j') => Some(Dir::Down),
            KeyCode::Left | KeyCode::Char('a' | 'h') => Some(Dir::Left),
            KeyCode::Right | KeyCode::Char('d' | 'l') => Some(Dir::Right),
            _ => None,
        };
        if let Some(dir) = dir {
            if self.won {
                return;
            }
            if self.game.anim.is_some() {
                self.queued = Some(dir);
            } else {
                self.game.try_move(dir, now);
            }
            return;
        }
        self.queued = None;
        match code {
            KeyCode::Char('u' | 'z') | KeyCode::Backspace => self.game.undo(),
            KeyCode::Char('y') => self.game.redo(now),
            KeyCode::Char('r') => self.game.restart(),
            KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Char('n') if self.won => self.next(),
            KeyCode::Char('n') => self.next(),
            KeyCode::Char('p') => self.start(self.current.saturating_sub(1)),
            KeyCode::Esc | KeyCode::Char('q') => self.screen = Screen::Menu,
            _ => {}
        }
    }

    fn next(&mut self) {
        if self.current + 1 < self.levels.len() {
            self.start(self.current + 1);
        } else {
            self.screen = Screen::Menu;
        }
    }

    pub fn render(&mut self, frame: &mut Frame, now: Instant) {
        let area = frame.area();
        frame
            .buffer_mut()
            .set_style(area, Style::new().bg(color(VOID)).fg(TEXT));
        match self.screen {
            Screen::Menu => self.render_menu(frame, area),
            Screen::Play => self.render_play(frame, area, now),
        }
    }

    fn render_menu(&mut self, frame: &mut Frame, area: Rect) {
        let solved = self
            .levels
            .iter()
            .filter(|l| self.progress.get(l.id).is_some())
            .count();
        let [title, list, help] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .areas(area);

        frame.render_widget(
            Paragraph::new(vec![
                Line::from("S H O V E".bold().fg(ACCENT)),
                Line::from(
                    format!(
                        "{} · {solved}/{} solved",
                        self.collection,
                        self.levels.len()
                    )
                    .fg(DIM),
                ),
            ])
            .centered(),
            title,
        );

        let items: Vec<ListItem> = self
            .levels
            .iter()
            .enumerate()
            .map(|(i, l)| {
                let (mark, best) = match self.progress.get(l.id) {
                    Some(b) => (
                        Span::from("✓ ").fg(Color::Rgb(0x8f, 0xd1, 0x6a)),
                        format!("  {} moves", b.moves),
                    ),
                    None => (Span::from("  "), String::new()),
                };
                ListItem::new(Line::from(vec![
                    mark,
                    Span::from(format!("{:>3}  ", i + 1)).fg(DIM),
                    Span::from(l.title.clone()),
                    Span::from(best).fg(DIM),
                ]))
            })
            .collect();
        let width = 48.min(list.width);
        let list = Rect {
            x: list.x + (list.width - width) / 2,
            width,
            ..list
        };
        frame.render_stateful_widget(
            List::new(items)
                .highlight_symbol("▶ ")
                .highlight_style(Style::new().fg(ACCENT).add_modifier(Modifier::BOLD)),
            list,
            &mut self.menu,
        );

        frame.render_widget(
            Paragraph::new("↑↓ select · enter play · q quit".fg(DIM)).centered(),
            help,
        );
    }

    fn render_play(&mut self, frame: &mut Frame, area: Rect, now: Instant) {
        let [status, board, help] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .areas(area);

        let level = &self.game.level;
        let left = Line::from(vec![
            Span::from(format!(" {}/{} ", self.current + 1, self.levels.len())).fg(DIM),
            Span::from(level.title.clone()).bold(),
        ]);
        let mut right = format!("moves {}  pushes {} ", self.game.moves, self.game.pushes);
        if let Some(b) = self.progress.get(level.id) {
            right = format!("best {}  ·  {right}", b.moves);
        }
        frame.render_widget(Paragraph::new(left), status);
        frame.render_widget(Paragraph::new(right.fg(DIM)).right_aligned(), status);

        match pick_set(&self.sets, &self.game, board) {
            Some(set) => frame.render_widget(
                Board {
                    game: &self.game,
                    set,
                    now,
                },
                board,
            ),
            None => {
                let need = format!(
                    "Terminal too small: need {}x{}",
                    level.width * 4,
                    level.height * 2 + 2
                );
                let y = board.y + board.height / 2;
                frame.render_widget(
                    Paragraph::new(need).centered(),
                    Rect {
                        y,
                        height: 1,
                        ..board
                    },
                );
            }
        }

        if self.won {
            let msg = format!(
                "Solved in {} moves, {} pushes",
                self.game.moves, self.game.pushes
            );
            let w = (msg.len() as u16 + 6).min(board.width);
            let popup = Rect {
                x: board.x + (board.width - w) / 2,
                y: board.y + board.height.saturating_sub(5) / 2,
                width: w,
                height: 5.min(board.height),
            };
            frame.render_widget(Clear, popup);
            frame.render_widget(
                Paragraph::new(vec![
                    Line::from(msg),
                    Line::from("enter: next level".fg(DIM)),
                ])
                .centered()
                .block(
                    Block::bordered()
                        .border_style(Style::new().fg(ACCENT))
                        .style(Style::new().bg(color(VOID))),
                )
                .bold(),
                popup,
            );
        }

        frame.render_widget(
            Paragraph::new(
                "arrows/wasd move · u undo · y redo · r restart · n/p next/prev · q menu".fg(DIM),
            )
            .centered(),
            help,
        );
    }
}
