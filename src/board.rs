#[derive(Clone, Copy, PartialEq, Default)]
pub enum CellState
{
    #[default]
    Hidden,
    Opened,
    Flagged,
}

#[derive(Clone, Copy, Default)]
pub struct Cell
{
    pub mine: bool,
    pub adjacent: u8,
    pub state: CellState,
}

pub const NEIGHBORS: [(isize, isize); 8] =
[
    (-1, -1), (-1, 0), (-1, 1),
    ( 0, -1),          ( 0, 1),
    ( 1, -1), ( 1, 0), ( 1, 1),
];

pub const LITE_NEIGHBORS: [(isize, isize); 4] =
[
            (-1, 0),
    (0, -1),        (0, 1),
            ( 1, 0),
];

pub struct Board
{
    pub cursor_x: usize,
    pub cursor_y: usize,
    pub start: bool,
    pub timer: u32,
    pub map_width: usize,
    pub map_height: usize,
    pub bombs_percentual: usize,
    pub bombs: usize,
    pub flags: usize,
    pub cells: Vec<Cell>,
    pub defeat: bool,
    pub ncells: usize, //this variable is used to check if the defeat is actually a win 
}

impl Board {
    pub fn new() -> Self {
        let map_width = 30;
        let map_height = 16;
        Self {
            cursor_x: 0,
            cursor_y: 0,
            start: false,
            timer: 0,
            map_width,
            map_height,
            bombs_percentual: 16,
            bombs: map_height*map_width*16/100,
            flags: map_height*map_width*16/100,
            cells: vec![Cell::default(); map_height*map_width],
            defeat: false,
            ncells: 0,
        }
    }

    pub fn reset(&mut self, full_reset: bool) { 
        self.timer = 0;
        self.defeat = false; 
        if full_reset
        {
            self.cells  = vec![Cell::default(); self.map_height*self.map_width];
            self.start  = false;
            self.flags  = self.bombs;
            self.ncells = 0;
        }
        else
        {
            for cell in &mut self.cells
            {
                cell.state = CellState::Hidden;
            }
        }
    }

    pub fn on_tick(&mut self)
    {
        if self.start && !self.defeat {self.timer += 1;}
    }

    pub fn move_cursor(&mut self, dx: isize, dy: isize)
    {
        let max_x = self.map_width.saturating_sub(2);
        let max_y = self.map_height.saturating_sub(2);

        let new_x = self.cursor_x.wrapping_add_signed(dx);
        let new_y = self.cursor_y.wrapping_add_signed(dy);

        self.cursor_x = new_x.clamp(1, max_x);
        self.cursor_y = new_y.clamp(1, max_y);
    }

    pub fn gameover(&mut self)
    { 
        if self.ncells != 0
        {
            //Show all the bombs in the map
            for k in 1..=self.map_height.saturating_sub(2) {
                for j in 1..=self.map_width.saturating_sub(2) {
                    let address = self.address(j, k);
                    if self.cells[address].mine
                    {
                        self.cells[address].state=CellState::Opened;
                    }
                }
            }
        }
        self.defeat=true;
    }

    pub fn click(&mut self, x: usize, y: usize)
    {
        let address = self.address(x, y);
        if self.cells[address].state != CellState::Flagged && self.cells[address].mine
        {
            //cells[address].state=CellState::Opened;
            self.gameover();
        }
        else if let CellState::Hidden = self.cells[address].state
        {
            self.cells[address].state=CellState::Opened;
            //expand if the cell is numberless
            if self.cells[address].adjacent == 0
            {
                self.expand(x, y, false);
            }
            else
            {
                self.ncells-=1;
            }
        }
        //if already clicked then expand
        else if let CellState::Opened = self.cells[address].state
        {
            //only if the flags respect the number
            if self.missing_number_counter(x, y)==0 
            {
                self.expand(x, y, true);
            }
        }
        if self.ncells==0
        {
            self.gameover();
        }
    }
    //flag placer
    pub fn click2(&mut self)
    {
        if self.start
        {
            let address = self.address(self.cursor_x, self.cursor_y);
            if let CellState::Hidden = self.cells[address].state
            {
                if self.flags > 0
                {
                    self.cells[address].state = CellState::Flagged;
                    self.flags-=1;
                }
            }
            else if let CellState::Flagged = self.cells[address].state
            {
                self.cells[address].state = CellState::Hidden;
                self.flags+=1;
            }
        }
    }
    //the function check if a cell next to the called one is already clicked.
    //If not then it click it and if it's an empty cell then it calls another expand,
    //if there's a bomb is gameover
    //if there's a number it reduce the ncell variable(numbered cells) by 1 
    pub fn expand(&mut self, j: usize, k: usize, click: bool)
    {
        for (dx, dy) in NEIGHBORS
        {
            let nj = j.wrapping_add_signed(dx);
            let nk = k.wrapping_add_signed(dy);
            if nj < 1 || nj > self.map_width - 2 {continue;}
            if nk < 1 || nk > self.map_height - 2 {continue;}
            let address = self.address(nj, nk);
            let hidden = CellState::Hidden == self.cells[address].state;
            let flagged = CellState::Flagged == self.cells[address].state;
            if hidden || (!click && flagged)
            {
                self.cells[address].state = CellState::Opened;
                if self.cells[address].mine {self.gameover();}
                else if self.cells[address].adjacent==0 {self.expand(nj, nk, false);}
                else {self.ncells = self.ncells.saturating_sub(1);}
            }
        }
    }
    
    pub fn missing_number_counter(&self, x: usize, y: usize) -> u8
    {
        let bomb_count = self.cells[self.address(x, y)].adjacent;
        if bomb_count==0 {return 0;}
        bomb_count - self.neighbors_state(x, y, CellState::Flagged) 
    }
    pub fn address(&self, x: usize, y: usize) -> usize
    {
        x+y*self.map_width
    }

    pub fn neighbors_state(&self, x: usize, y: usize, state: CellState) -> u8
    {
        let mut counter = 0;
        for (dx, dy) in NEIGHBORS
        {
            let nj = x.wrapping_add_signed(dx);
            let nk = y.wrapping_add_signed(dy);
            if nj < 1 || nj > self.map_width - 2 {continue;}
            if nk < 1 || nk > self.map_height - 2 {continue;}
            let address = self.address(nj, nk);
            if state == self.cells[address].state {counter+=1;}
        }
        counter
    }

    pub fn flag_neighbors(&mut self, x: usize, y: usize) -> bool
    {
        let mut changed = false;
        for (dx, dy) in NEIGHBORS
        {
            let nj = x.wrapping_add_signed(dx);
            let nk = y.wrapping_add_signed(dy);
            if nj < 1 || nj > self.map_width - 2 {continue;}
            if nk < 1 || nk > self.map_height - 2 {continue;}
            let address=self.address(nj, nk);
            if self.cells[address].state == CellState::Hidden
            {
                self.cells[address].state = CellState::Flagged;
                changed = true;
            }
        }
        changed
    }

    pub fn set_bombs_percentual(&mut self) -> usize
    {
        self.bombs*100/self.map_height/self.map_width
    }

    pub fn set_bombs_number(&mut self) -> usize
    {
        self.map_height*self.map_width*self.bombs_percentual/100
    }
}
