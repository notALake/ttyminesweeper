extern crate ratatui;
extern crate crossterm;

use crossterm::{event::{self, Event, KeyEventKind}, terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen}, ExecutableCommand,};
use ratatui::prelude::*;
use std::{io::{stdout, Result}, time::{Duration, Instant}};

mod board;
mod ui;
mod buttons;
mod generate;
mod menu;

use crate::board::Board;
use crate::menu::{Options, GameState};

fn main() -> Result<()>
{
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    let mut board = Board::new();
    let mut menu = Options::new();
    let tick_rate = Duration::from_secs(1);
    let mut last_tick = Instant::now();
    while !menu.should_quit
    {
        let size = terminal.size()?;
        menu.pause = size.width < menu.width_limit || size.height < menu.height_limit;
        terminal.draw(|frame| ui::render(frame, &board, &menu))?;
        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or(Duration::from_secs(0));
        if event::poll(timeout)?
        && let Event::Key(key) = event::read()?
        && key.kind == KeyEventKind::Press
        {
            buttons::buttons(&mut board, &mut menu, key);
        }
        if last_tick.elapsed() >= tick_rate
        {
            if let GameState::Playing = menu.state{board.on_tick();}
            last_tick = Instant::now();
        }
    }
    disable_raw_mode()?;
    stdout().execute(LeaveAlternateScreen)?;
    Ok(())
}
