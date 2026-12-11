use crossterm::{event::{KeyCode, KeyEvent}};
use crate::board::Board;
use crate::generate;
use crate::menu::{Options, GameState};

pub fn buttons(board: &mut Board, menu: &mut Options, key: KeyEvent)
{
    //To avoid actions when the player can't see it
    if menu.pause
    {
        if let KeyCode::Char('q') = key.code
        {
            menu.should_quit = true;
        }
    }
    //----------------MENU----------------------------------------------------
    else if let GameState::Menu = menu.state
    {
        if menu.guide
        {
            if let KeyCode::Char('q') = key.code
            {
                menu.guide=false;
            }
        }
        else
        {
            match key.code
            {
                KeyCode::Char('q') =>
                {
                    menu.should_quit = true;
                },
                KeyCode::Enter =>
                {
                    menu.selection_menu.enter(board, menu);
                }
                KeyCode::Up | KeyCode::Char('w') =>
                {
                    menu.selection_menu = menu.selection_menu.prev();
                },
                KeyCode::Down | KeyCode::Char('s') =>
                {
                    menu.selection_menu = menu.selection_menu.next();
                },
                _ => {}
            }
        }
    }
    //----------------MAP----------------------------------------------------
    else if let GameState::MapSize = menu.state
    {
        match key.code
        {
            KeyCode::Enter | KeyCode::Char('q') | KeyCode::Backspace =>
            {
                menu.selection_map.enter(board, menu);
            },
            KeyCode::Up | KeyCode::Char('w') =>
            {
                menu.selection_map.up(board);
            },
            KeyCode::Down | KeyCode::Char('s') =>
            {
                menu.selection_map = menu.selection_map.down(board);
            },
            KeyCode::Right | KeyCode::Char('d') =>
            {
                menu.selection_map = menu.selection_map.right(board);
            },
            KeyCode::Left | KeyCode::Char('a') =>
            {
                menu.selection_map = menu.selection_map.left(board);
            },
            _ => {}
        }
    }
    //----------------BOMBS----------------------------------------------------
    else if let GameState::Bombs = menu.state
    {
        match key.code
        {
            KeyCode::Enter | KeyCode::Char('q') | KeyCode::Backspace =>
            {
                menu.selection_bombs.enter(menu);
            },
            KeyCode::Up | KeyCode::Char('w') =>
            {
                menu.selection_bombs.up(board);
            },
            KeyCode::Down | KeyCode::Char('s') =>
            {
                menu.selection_bombs = menu.selection_bombs.down(board);
            },
            KeyCode::Right | KeyCode::Char('d') =>
            {
                menu.selection_bombs = menu.selection_bombs.right(board);
            },
            KeyCode::Left | KeyCode::Char('a') =>
            {
                menu.selection_bombs = menu.selection_bombs.left(board);
            },
            _ => {}
        }
    }
    //----------------GAME----------------------------------------------------
    else if let GameState::Playing = menu.state
    {
        if !board.defeat
        {
            match key.code
            {
                KeyCode::Char('q') => menu.should_quit = true,
                //Every movement is real movement + 1, to use it with unsigned int
                KeyCode::Left | KeyCode::Char('a') => board.move_cursor(-1, 0),
                KeyCode::Right | KeyCode::Char('d') => board.move_cursor(1, 0),
                KeyCode::Up | KeyCode::Char('w') => board.move_cursor(0, -1),
                KeyCode::Down | KeyCode::Char('s') => board.move_cursor(0, 1),
                KeyCode::Char('k') | KeyCode::Char('z') | KeyCode::Char('f') => board.click2(),
                KeyCode::Char(' ') | KeyCode::Enter | KeyCode::Char('l') | KeyCode::Char('x') =>
                {
                    //Generate if the game ain't started yet 
                    if !board.start {generate::generator(board, menu.guessfree); board.start=true;}
                    board.click(board.cursor_x, board.cursor_y);
                },
                _ => {}
            }
        }
        else
        {
            match key.code
            {
                KeyCode::Char('q') => menu.should_quit=true,
                KeyCode::Enter =>
                {
                    menu.state = GameState::Menu;
                    board.reset(true);
                },
                _ => {}
            }
        }
    }
}

