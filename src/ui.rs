use ratatui::{layout::{Constraint, Direction, Layout, Rect}, style::{Color, Style, Modifier}, widgets::{Block, Borders, Paragraph, Wrap}, Frame, prelude::Stylize,};
use crate::board::{Board, CellState};
use crate::menu::{Options, GameState, SelectedMenu, SelectedMapSize, SelectedBombs};

const TITLE: &str = r#"
        __  __   _   __     _   ______   ______  __              __  ______   ______   ______    ______   _______    
       /  \/  | | | |   \  | | |  ____| /  ____| \ \            / / |  ____| |  ____| |   _  \  |  ____| |   _   \   
      / /\ /| | | | | |\ \ | | | |____  | |____   \ \    /\    / /  | |____  | |____  |  |_|  | | |____  |  |_|   |  
     / /    | | | | | | \ \| | |  ____| \____  \   \ \  /  \  / /   |  ____| |  ____| |  ____/  |  ____| |  _   _/   
    / /     | | | | | |  \   | | |____   ____| |    \ \/ /\ \/ /    | |____  | |____  | |       | |____  | |  \ \    
   /_/      |_| |_| |_|   \__| |______| |______/     \__/  \__/     |______| |______| |_|       |______| |_|   \_\   
"#;

const FIRSTHALFTITLE: &str = r#"
        __  __   _   __     _   ______ 
       /  \/  | | | |   \  | | |  ____|
      / /\ /| | | | | |\ \ | | | |____ 
     / /    | | | | | | \ \| | |  ____|
    / /     | | | | | |  \   | | |____ 
   /_/      |_| |_| |_|   \__| |______|
"#;

const SECONDHALFTITLE: &str = r#"
    ______  __              __  ______   ______   ______    ______   _______
   /  ____| \ \            / / |  ____| |  ____| |   _  \  |  ____| |   _   \
   | |____   \ \    /\    / /  | |____  | |____  |  |_|  | | |____  |  |_|   |
   \____  \   \ \  /  \  / /   |  ____| |  ____| |  ____/  |  ____| |  _   _/
    ____| |    \ \/ /\ \/ /    | |____  | |____  | |       | |____  | |  \ \
   |______/     \__/  \__/     |______| |______| |_|       |______| |_|   \_\
"#;

pub fn render(frame: &mut Frame, board: &Board, menu: &Options) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(frame.area());

    let borders = Block::default().borders(Borders::ALL);
    
    if menu.pause 
    {
        frame.render_widget(Paragraph::new(format!("Increase your terminal size to at least {}x{} or press q to quit", menu.width_limit, menu.height_limit)).wrap(Wrap { trim: true }), frame.area());
    }
    else
    {
        if let GameState::Menu = menu.state
        {
            if !menu.guide
            {
                let mut play = Paragraph::new("Play!".to_string());
                let mut guide = Paragraph::new("Guide".to_string());
                let mut guessfree = Paragraph::new("GuessFree".to_string());
                let mut map = Paragraph::new("Map".to_string());
                let mut bombs = Paragraph::new("Bombs".to_string());
                let mut quit = Paragraph::new("Quit?".to_string());        
                if menu.guessfree
                {
                    guessfree=guessfree.style(Style::default().fg(Color::Rgb(0,255,0)));
                }
                else
                {
                    guessfree=guessfree.style(Style::default().fg(Color::Rgb(255,0,0)));
                }

                if let SelectedMenu::Play = menu.selection_menu
                {
                    play=play.add_modifier(Modifier::REVERSED);
                }
                else if let SelectedMenu::Guide = menu.selection_menu
                {
                    guide=guide.add_modifier(Modifier::REVERSED);
                }
                else if let SelectedMenu::GuessFree = menu.selection_menu
                {
                    guessfree=guessfree.add_modifier(Modifier::REVERSED);
                }
                else if let SelectedMenu::OptionsMap = menu.selection_menu
                {
                    map=map.add_modifier(Modifier::REVERSED);
                }
                else if let SelectedMenu::OptionsBomb = menu.selection_menu
                {
                    bombs=bombs.add_modifier(Modifier::REVERSED);
                }
                else if let SelectedMenu::Quit = menu.selection_menu
                {
                    quit=quit.add_modifier(Modifier::REVERSED);
                }
                if frame.area().width<140 || frame.area().height<35
                {
                    frame.render_widget(&borders, center_area(frame.area(), frame.area().width-5, frame.area().height-3));
                    frame.render_widget(Paragraph::new(FIRSTHALFTITLE.trim_matches('\n')), ratatui::layout::Rect{x: (frame.area().width/2+10).saturating_sub(60)+1, y: frame.area().height/2-8, width: 118, height: 6});
                    frame.render_widget(Paragraph::new(SECONDHALFTITLE.trim_matches('\n')), ratatui::layout::Rect{x: (frame.area().width/2+10).saturating_sub(60)+1, y: frame.area().height/2+2, width: 118, height: 6});
                    frame.render_widget(&play, ratatui::layout::Rect{x: frame.area().width/2+36, y: frame.area().height/2-5, width: 5, height: 1});
                    frame.render_widget(&guide, ratatui::layout::Rect{x: frame.area().width/2+36, y: frame.area().height/2-3, width: 5, height: 1});
                    frame.render_widget(&guessfree, ratatui::layout::Rect{x: frame.area().width/2+34, y: frame.area().height/2-1, width: 9, height: 1});
                    frame.render_widget(&map, ratatui::layout::Rect{x: frame.area().width/2+37, y: frame.area().height/2+1, width: 3, height:1});
                    frame.render_widget(&bombs, ratatui::layout::Rect{x: frame.area().width/2+36, y: frame.area().height/2+3, width: 5, height: 1});
                    frame.render_widget(&quit, ratatui::layout::Rect{x: frame.area().width/2+36, y: frame.area().height/2+5, width: 5, height: 1});
                } 
                //---------------NORMAL-SIZE-----------------
                else
                {
                    frame.render_widget(&borders, center_area(frame.area(), frame.area().width-10, frame.area().height-6));
                    frame.render_widget(Paragraph::new(TITLE.trim_matches('\n')), ratatui::layout::Rect{x: (frame.area().width/2).saturating_sub(60)+1, y: frame.area().height/2-12, width: 118, height: 6});

                    frame.render_widget(&play, ratatui::layout::Rect{x: frame.area().width/2-3, y: frame.area().height/2, width: 5, height: 1});
                    frame.render_widget(&guide, ratatui::layout::Rect{x: frame.area().width/2-3, y: frame.area().height/2+2, width: 5, height: 1});
                    frame.render_widget(&guessfree, ratatui::layout::Rect{x: frame.area().width/2-5, y: frame.area().height/2+4, width: 9, height: 1});
                    frame.render_widget(&map, ratatui::layout::Rect{x: frame.area().width/2-2, y: frame.area().height/2+6, width: 3, height:1});
                    frame.render_widget(&bombs, ratatui::layout::Rect{x: frame.area().width/2-3, y: frame.area().height/2+8, width: 5, height: 1});
                    frame.render_widget(&quit, ratatui::layout::Rect{x: frame.area().width/2-3, y: frame.area().height/2+10, width: 5, height: 1});
                }
            }
            else
            {
                frame.render_widget(&borders, center_area(frame.area(), frame.area().width.saturating_sub(144)+60, frame.area().height.saturating_sub(40)+8));
                frame.render_widget(Paragraph::new("Press k, z or f to flag\nPress Space, Enter, x or l to open a cell\nPress q to quit".to_string()), ratatui::layout::Rect{x: (frame.area().width/2).saturating_sub(48)+22, y: (frame.area().height/2).saturating_sub(8)+6, width: 42, height: 4});
            }
        }
        else if let GameState::MapSize = menu.state
        {
            let mut profile1=Paragraph::new("9x9".to_string());
            let mut profile2=Paragraph::new("30x16".to_string());
            let mut custom=Paragraph::new("Custom".to_string());
            let mut width=Paragraph::new(format!("Width: {}", board.map_width));
            let mut height=Paragraph::new(format!("Height: {}", board.map_height));
            if let SelectedMapSize::Profile1 = menu.selection_map
            {
                profile1=profile1.add_modifier(Modifier::REVERSED);
            }
            else if let SelectedMapSize::Profile2 = menu.selection_map
            {
                profile2=profile2.add_modifier(Modifier::REVERSED);
            }
            else if let SelectedMapSize::Width = menu.selection_map
            {
                custom=custom.add_modifier(Modifier::REVERSED);
                width=width.add_modifier(Modifier::REVERSED);
            }
            else if let SelectedMapSize::Height = menu.selection_map
            {
                custom=custom.add_modifier(Modifier::REVERSED);
                height=height.add_modifier(Modifier::REVERSED);
            }
            frame.render_widget(&borders, center_area(frame.area(), frame.area().width-10, frame.area().height-6));
            frame.render_widget(&profile1, ratatui::layout::Rect{x: frame.area().width/4-1, y: frame.area().height/2-3, width: 3, height: 1});
            frame.render_widget(&profile2, ratatui::layout::Rect{x: frame.area().width/2-2, y: frame.area().height/2-3, width: 5, height: 1});
            frame.render_widget(&custom, ratatui::layout::Rect{x: frame.area().width*3/4-3, y: frame.area().height/2-3, width: 6, height: 1});
            frame.render_widget(&width, ratatui::layout::Rect{x: frame.area().width/3-5, y: frame.area().height/2+2, width: 10, height: 1});
            frame.render_widget(&height, ratatui::layout::Rect{x: frame.area().width*2/3-5, y: frame.area().height/2+2, width: 11, height: 1});
        }

        else if let GameState::Bombs = menu.state
        {
            let mut easy=Paragraph::new("Easy".to_string());
            let mut medium=Paragraph::new("Medium".to_string());
            let mut hard=Paragraph::new("Hard".to_string());
            let mut custom=Paragraph::new("Custom".to_string());
            let mut number=Paragraph::new(format!("Number: {}", board.bombs));
            let mut percentual=Paragraph::new(format!("Percentual: {}", board.bombs_percentual));
            if let SelectedBombs::Easy = menu.selection_bombs
            {
                easy=easy.add_modifier(Modifier::REVERSED);
            }
            else if let SelectedBombs::Medium = menu.selection_bombs
            {
                medium=medium.add_modifier(Modifier::REVERSED);
            }
            else if let SelectedBombs::Hard = menu.selection_bombs
            {
                hard=hard.add_modifier(Modifier::REVERSED);
            }
            else if let SelectedBombs::Number = menu.selection_bombs
            {
                custom=custom.add_modifier(Modifier::REVERSED);
                number=number.add_modifier(Modifier::REVERSED);
            }
            else if let SelectedBombs::Percentual = menu.selection_bombs
            {
                custom=custom.add_modifier(Modifier::REVERSED);
                percentual=percentual.add_modifier(Modifier::REVERSED);
            }
            frame.render_widget(&borders, center_area(frame.area(), frame.area().width-10, frame.area().height-6));
            frame.render_widget(&easy, ratatui::layout::Rect{x: frame.area().width/5-2, y: frame.area().height/2-3, width: 4, height: 1});
            frame.render_widget(&medium, ratatui::layout::Rect{x: frame.area().width/5*2-3, y: frame.area().height/2-3, width: 6, height: 1});
            frame.render_widget(&hard, ratatui::layout::Rect{x: frame.area().width/5*3-2, y: frame.area().height/2-3, width: 4, height: 1});
            frame.render_widget(&custom, ratatui::layout::Rect{x: frame.area().width/5*4-3, y: frame.area().height/2-3, width: 6, height: 1});
            frame.render_widget(&number, ratatui::layout::Rect{x: frame.area().width/3-5, y: frame.area().height/2+2, width: 11, height: 1});
            frame.render_widget(&percentual, ratatui::layout::Rect{x: frame.area().width*2/3-7, y: frame.area().height/2+2, width: 15, height: 1}); 
        }
        else if let GameState::Playing = menu.state
        { 
            frame.render_widget(&borders, center_area(chunks[0], frame.area().width, frame.area().height));
            frame.render_widget(Paragraph::new(format!("Timer: {}", board.timer)).style(Style::default().fg(Color::Rgb(0,255,0))), ratatui::layout::Rect{x: 6, y: 1, width: 13, height: 1});
            //VICTORY
            if board.start && board.ncells==0
            {
                frame.render_widget(Paragraph::new("VICTORY".to_string()).style(Style::default().fg(Color::Rgb(0,0,255))), ratatui::layout::Rect{x: frame.area().width/2-3, y: 1, width: 10, height: 1});
                frame.render_widget(Paragraph::new(" Press Enter to Continue ".to_string()).style(Style::default().fg(Color::Rgb(255,255,255))), ratatui::layout::Rect{x: frame.area().width/2-12, y: 2, width: 25, height: 1});
            }
            //DEFEAT
            else if board.defeat
            {
                frame.render_widget(Paragraph::new("DEFEAT".to_string()).style(Style::default().fg(Color::Rgb(255,0,0))), ratatui::layout::Rect{x: frame.area().width/2-3, y: 1, width: 10, height: 1});
                frame.render_widget(Paragraph::new(" Press Enter to Continue ".to_string()).style(Style::default().fg(Color::Rgb(255,255,255))), ratatui::layout::Rect{x: frame.area().width/2-12, y: 2, width: 25, height: 1});
            }
            else
            {
                frame.render_widget(Paragraph::new("Minesweeper".to_string()).style(Style::default().fg(Color::Rgb(255,255,255))), ratatui::layout::Rect{x: frame.area().width/2-4, y: 1, width: 15, height: 1});
            }
            frame.render_widget(Paragraph::new(format!("Flags: {}", board.flags)).style(Style::default().fg(Color::Rgb(255,0,0))), ratatui::layout::Rect{x: frame.area().width-15, y: 1, width: 13, height: 1});
            let game_area = center_area(chunks[1], board.map_width as u16, board.map_height as u16);
            frame.render_widget(&borders, game_area);
            for k in 1..=board.map_height.saturating_sub(2)
            {
                for j in 1..=board.map_width.saturating_sub(2)
                {
                    let address = board.address(j, k);
                    let mut num = ' ';
                    let mut style = Style::default().bg(Color::Rgb(1,1,1));
                    let num_rect = ratatui::layout::Rect{x: game_area.x + j as u16, y: game_area.y + k as u16, width: 1, height: 1,};
                    if let CellState::Opened = board.cells[address].state
                    {
                        if board.cells[address].mine
                        {
                            (num, style) = ('©', Style::default().fg(Color::Rgb(255,255,255)).bg(Color::Rgb(1,1,1)));
                        }
                        else
                        {
                            (num, style) = match board.cells[address].adjacent
                            {
                                8 => ('8', Style::default().fg(Color::Rgb(255,0,0)).bg(Color::Rgb(64,64,64))),
                                7 => ('7', Style::default().fg(Color::Rgb(255,50,0)).bg(Color::Rgb(64,64,64))),
                                6 => ('6', Style::default().fg(Color::Rgb(255,100,0)).bg(Color::Rgb(64,64,64))),
                                5 => ('5', Style::default().fg(Color::Rgb(255,180,0)).bg(Color::Rgb(64,64,64))),
                                4 => ('4', Style::default().fg(Color::Rgb(255,255,0)).bg(Color::Rgb(64,64,64))),
                                3 => ('3', Style::default().fg(Color::Rgb(170,255,0)).bg(Color::Rgb(64,64,64))),
                                2 => ('2', Style::default().fg(Color::Rgb(80,255,0)).bg(Color::Rgb(64,64,64))),
                                1 => ('1', Style::default().fg(Color::Rgb(0,255,0)).bg(Color::Rgb(64,64,64))),
                                _ => (' ', Style::default().bg(Color::Rgb(64,64,64))),
                            };
                        }
                    }
                    else if let CellState::Flagged = board.cells[address].state
                    {
                        num = 'F';
                        style = Style::default().fg(Color::Rgb(255, 0, 0)).bg(Color::Rgb(1,1,1));
                    }
                    if j==board.cursor_x && k==board.cursor_y {style = style.add_modifier(Modifier::REVERSED);}
                    if !(board.map_width as u16>frame.area().width || board.map_height as u16>frame.area().height) {frame.buffer_mut()[(num_rect.x, num_rect.y)].set_char(num).set_style(style);}
                }
            }
        }
    }

    fn center_area(area: Rect, width: u16, height: u16) -> Rect
    {
        let vertical = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(height),
                Constraint::Fill(1),
            ])
            .split(area);

        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(width),
                Constraint::Fill(1),
            ])
            .split(vertical[1])[1]
    }
}
