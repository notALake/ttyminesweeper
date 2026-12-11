use crate::Board;

pub enum GameState {
    Menu,
    MapSize,
    Bombs,
    Playing,
}

pub struct Options
{
    pub state: GameState,
    pub selection_menu: SelectedMenu,
    pub selection_map: SelectedMapSize,
    pub selection_bombs: SelectedBombs,
    pub width_limit: u16,
    pub height_limit: u16,
    pub should_quit: bool,
    pub guessfree: bool,
    pub guide: bool,
    pub pause: bool,
}

impl Options
{
    pub fn new() -> Self
    {
        Self
        {
            state: GameState::Menu,
            selection_menu: SelectedMenu::Play,
            selection_map: SelectedMapSize::Profile2,
            selection_bombs: SelectedBombs::Medium,
            width_limit: 104,
            height_limit: 20,
            should_quit: false,
            guessfree: true,
            guide: false,
            pause: true,
        }
    }
}

#[derive(Clone, Copy)]
pub enum SelectedMenu
{
    Play,
    Guide,
    GuessFree,
    OptionsMap,
    OptionsBomb,
    Quit,
}

#[derive(Clone, Copy)]
pub enum SelectedMapSize
{
    Width,
    Height,
    Profile1,
    Profile2,
}

#[derive(Clone, Copy)]
pub enum SelectedBombs
{
    Easy,
    Medium,
    Hard,
    Number,
    Percentual,
}

impl SelectedMenu
{
    pub fn next(self) -> Self
    {
        match self
        {
            SelectedMenu::Play => SelectedMenu::Guide,
            SelectedMenu::Guide => SelectedMenu::GuessFree,
            SelectedMenu::GuessFree => SelectedMenu::OptionsMap,
            SelectedMenu::OptionsMap => SelectedMenu::OptionsBomb,
            SelectedMenu::OptionsBomb => SelectedMenu::Quit,
            SelectedMenu::Quit => SelectedMenu::Play,
        }
    }
    pub fn prev(self) -> Self
    {
        match self
        {
            SelectedMenu::Play => SelectedMenu::Quit,
            SelectedMenu::Guide => SelectedMenu::Play,
            SelectedMenu::GuessFree => SelectedMenu::Guide,
            SelectedMenu::OptionsMap => SelectedMenu::GuessFree,
            SelectedMenu::OptionsBomb => SelectedMenu::OptionsMap,
            SelectedMenu::Quit => SelectedMenu::OptionsBomb,
        }
    }
    pub fn enter(self, board: &mut Board, menu: &mut Options)
    {
        match self
        {
            SelectedMenu::Play =>
            {
                board.cursor_x = board.map_width-board.map_width/2;
                board.cursor_y = board.map_height-board.map_height/2;
                board.reset(false);
                menu.state = GameState::Playing;
            },
            SelectedMenu::Guide => menu.guide = true,
            SelectedMenu::GuessFree => menu.guessfree = !menu.guessfree,
            SelectedMenu::OptionsMap => menu.state = GameState::MapSize,
            SelectedMenu::OptionsBomb => menu.state = GameState::Bombs,
            SelectedMenu::Quit => menu.should_quit = true,
        }
    }
}

impl SelectedMapSize
{
    pub fn down(self, board: &mut Board) -> Self
    {
        match self
        {
            //Minimum size of the map
            SelectedMapSize::Width => {if board.map_width*board.map_height > 45 && board.map_width>4 {board.map_width-=1;}; self},
            SelectedMapSize::Height => {if board.map_width*board.map_height > 45 && board.map_height>4 {board.map_height-=1;}; self},
            _ => SelectedMapSize::Width,
        }
    }
    pub fn up(self, board: &mut Board)
    {
        match self
        {
            SelectedMapSize::Width => board.map_width +=1,
            SelectedMapSize::Height => board.map_height+=1,
            _ => {},
        }
    }
    pub fn right(self, board: &mut Board) -> Self
    {
        match self
        {
            SelectedMapSize::Profile1 =>
            {
                board.map_width=30;
                board.map_height=16;
                SelectedMapSize::Profile2
            }
            SelectedMapSize::Profile2 => SelectedMapSize::Width,
            SelectedMapSize::Width => SelectedMapSize::Height,
            SelectedMapSize::Height =>
            {
                board.map_width=9;
                board.map_height=9;
                SelectedMapSize::Profile1
            }
        }
    }
    pub fn left(self, board: &mut Board) -> Self
    {
        match self
        {
            SelectedMapSize::Profile2 =>
            {
                board.map_width=9;
                board.map_height=9;
                SelectedMapSize::Profile1
            }
            SelectedMapSize::Width =>
            {
                board.map_width=30;
                board.map_height=16;
                SelectedMapSize::Profile2
            }
            SelectedMapSize::Height => SelectedMapSize::Width,
            SelectedMapSize::Profile1 => SelectedMapSize::Height,
        }
    }
    pub fn enter(self, board: &mut Board, menu: &mut Options)
    {
        menu.state = GameState::Menu;
        if board.map_width > (10+menu.width_limit).into() {menu.width_limit=board.map_width as u16 +10;}
        if board.map_width < 104 {menu.width_limit=104;}
        if board.map_height > (5+menu.height_limit).into() {menu.height_limit=board.map_height as u16 +5;}
        if board.map_height < 20 {menu.height_limit=20;}
        board.bombs = board.set_bombs_number();
    }
}

impl SelectedBombs
{
    pub fn up(self, board: &mut Board)
    {
        match self
        {
            SelectedBombs::Number =>
            {
                board.bombs +=1;
                board.bombs_percentual = board.set_bombs_percentual();
            },
            SelectedBombs::Percentual =>
            {
                board.bombs_percentual+=1;
                board.bombs = board.set_bombs_number();
            },
            _ => {}
        }
    }
    pub fn down(self, board: &mut Board) -> Self
    {
        match self
        {
            SelectedBombs::Number =>
            {
                if board.bombs > 1
                {
                    board.bombs = board.bombs.saturating_sub(1);
                    board.bombs_percentual = board.set_bombs_percentual();
                }
                self
            },
            SelectedBombs::Percentual =>
            {
                if board.bombs_percentual > 1
                {
                    board.bombs_percentual = board.bombs_percentual.saturating_sub(1);
                    board.bombs = board.set_bombs_number();
                }
                self
            },
            _ => SelectedBombs::Number,
        }
    }
    pub fn right(self, board: &mut Board) -> Self
    {
        match self
        {
            SelectedBombs::Easy =>
            {
                board.bombs_percentual = 16;
                board.bombs = board.set_bombs_number();
                SelectedBombs::Medium
            },
            SelectedBombs::Medium =>
            {
                board.bombs_percentual = 21;
                board.bombs = board.set_bombs_number();
                SelectedBombs::Hard
            },
            SelectedBombs::Hard => SelectedBombs::Number,
            SelectedBombs::Number => SelectedBombs::Percentual,
            SelectedBombs::Percentual =>
            {
                board.bombs_percentual = 13;
                board.bombs = board.set_bombs_number();
                SelectedBombs::Easy
            },
        }
    }
    pub fn left(self, board: &mut Board) -> Self
    {
        match self
        {
            SelectedBombs::Medium =>
            {
                board.bombs_percentual = 13;
                board.bombs = board.set_bombs_number();
                SelectedBombs::Easy
            },
            SelectedBombs::Easy => SelectedBombs::Percentual,
            SelectedBombs::Percentual => SelectedBombs::Number,
            SelectedBombs::Number =>
            {
                board.bombs_percentual = 21;
                board.bombs = board.set_bombs_number();
                SelectedBombs::Hard
            },
            SelectedBombs::Hard =>
            {
                board.bombs_percentual = 16;
                board.bombs = board.set_bombs_number();
                SelectedBombs::Medium
            },
        }
    }
    pub fn enter(self, menu: &mut Options)
    {
        menu.state = GameState::Menu;
    }
}
