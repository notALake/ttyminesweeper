use crate::board::{Board, CellState, NEIGHBORS, LITE_NEIGHBORS};
use rand::seq::index;

pub fn generator(board: &mut Board, guessfree: bool) {
    generate(board);
    if guessfree
    {
        board.click(board.cursor_x, board.cursor_y);
        let mut edited = true;
        let mut loop_counter = 0;
        'main_loop: loop
        {
            for k in 1..=board.map_height.saturating_sub(2)
            {
                for j in 1..=board.map_width.saturating_sub(2)
                {
                    if board.cells[board.address(j, k)].state != CellState::Opened {continue;}
                    edited |= check(board, j, k);
                    if edited && guessfree_end(board) {break 'main_loop;}
                }
            } 
            if !edited {loop_counter=perturbating(board, loop_counter);}
            else{edited=false; loop_counter=0;}
        }
    }
}

pub fn check(board: &mut Board, x: usize, y: usize) -> bool
{
    if not_clicked_near_counter(board, x, y) == 0 {return false;}
    else if board.missing_number_counter(x, y) == 0 {board.click(x, y); return true;}
    else if board.missing_number_counter(x, y) == not_clicked_near_counter(board, x, y)
    {
       if board.flag_neighbors(x, y) {return true;} 
    }
    else if not_clicked_near_counter(board, x, y)<=4 && board.missing_number_counter(x, y)>=1
    {
        for (dx, dy) in LITE_NEIGHBORS
        {
            let wall_x = x.wrapping_add_signed(dx);
            let wall_y = y.wrapping_add_signed(dy);
            let next_x = x.wrapping_sub_signed(dx);
            let next_y = y.wrapping_sub_signed(dy);
            if board.cells[board.address(wall_x, wall_y)].state != CellState::Hidden && !board.cells[board.address(next_x, next_y)].mine
            {
                //if dx is 0, then we have to move across the x axis, to check if the other cells
                //are parts of the wall.
                //else the code move across the y axis
                if dx==0
                {
                    if !(wall_check(board, wall_x + 1, wall_y) && wall_check(board, wall_x - 1, wall_y)){continue;}
                }
                else
                {
                    if !(wall_check(board, wall_x, wall_y + 1) && wall_check(board, wall_x, wall_y - 1)){continue;}
                }
                if board.cells[board.address(next_x, next_y)].state != CellState::Opened {continue;}
                let remaining = board.missing_number_counter(next_x, next_y) - board.missing_number_counter(x, y);
                if remaining != 0 {continue;}
                let mut change=false;
                for i in -1..=1
                {
                    let mut click_x = next_x.wrapping_sub_signed(dx);
                    let mut click_y = next_y.wrapping_sub_signed(dy);
                    if dx==0
                    {
                        click_x = click_x.wrapping_add_signed(i)
                    }
                    else
                    {
                        click_y = click_y.wrapping_add_signed(i);
                    }
                    if click_x < 1 || click_x > board.map_width - 2 {continue;}
                    if click_y < 1 || click_y > board.map_height - 2 {continue;}
                    if board.cells[board.address(click_x, click_y)].state == CellState::Hidden
                    {
                        board.click(click_x, click_y);
                        change=true;
                    }
                }
                if change {return true;}
            }
        }
    }
    false
}

fn perturbating(board: &mut Board, mut loop_counter: u16) -> u16
{
    let mut rng = rand::rng();
    let mut x = 0;
    let mut y = 0;
    let mut j = 0;
    let mut k = 0;
    'bomb_found: for i in index::sample(&mut rng, board.cells.len(), board.map_width*board.map_height)
    {
        j = i % board.map_width;
        k = i / board.map_width;
        let address = board.address(j, k);
        if board.cells[address].state == CellState::Hidden && board.cells[address].mine
        {
            for (dx, dy) in NEIGHBORS
            {
                let nj = j.wrapping_add_signed(dx);
                let nk = k.wrapping_add_signed(dy);
                if nj < 1 || nj > board.map_width - 2 {continue;}
                if nk < 1 || nk > board.map_height - 2 {continue;}
                let adjacent = board.cells[board.address(nj, nk)].state == CellState::Opened;
                if adjacent {break 'bomb_found;}
            }
        }
    }
    
    for i in index::sample(&mut rng, board.cells.len(), board.map_width*board.map_height)
    {
        x = i % board.map_width;
        y = i / board.map_width;
        if board.cells[board.address(x, y)].state==CellState::Hidden && !board.cells[board.address(x, y)].mine && board.cells[board.address(x, y)].adjacent!=0{break;}
    }
    let mut bomb_count=0;
    for (dx, dy) in NEIGHBORS
    {
        let nj = j.wrapping_add_signed(dx);
        let nk = k.wrapping_add_signed(dy);
        if nj < 1 || nj > board.map_width - 2 {continue;}
        if nk < 1 || nk > board.map_height - 2 {continue;}
        if board.cells[board.address(nj, nk)].mine {bomb_count+=1;}
    }
    let address1=board.address(j, k);
    let address2=board.address(x, y);
    if loop_counter > 50 || !board.cells[address1].mine || x==0 || y==0 {generate(board); loop_counter = 0; board.click(board.cursor_x, board.cursor_y)}
    else
    {
        board.cells[address1].mine = false;
        board.cells[address1].adjacent = bomb_count;
        if board.cells[address1].adjacent==0 {board.ncells+=1;}
        board.cells[address2].mine = true;
        update_bombs_number(board);
        loop_counter+=1;
    }
    loop_counter
}

fn generate(board: &mut Board)
{
    board.reset(true);
    let mut count = 0;
    while count < board.bombs {
        let x = rand::random_range(1..=board.map_width.saturating_sub(2));
        let y = rand::random_range(1..=board.map_height.saturating_sub(2));
        let address = board.address(x, y);
        //The bomb is placed only if there's not a bomb in that place and it's not near the player's cursor
        if !board.cells[address].mine && !((x == board.cursor_x || (x+1) == board.cursor_x || (x-1) == board.cursor_x) && (y == board.cursor_y || (y+1) == board.cursor_y || (y-1) == board.cursor_y))
        {
            board.cells[address].mine = true;
            count += 1;
        }
    }
    update_bombs_number(board);
}

fn not_clicked_near_counter(board: &Board, x: usize, y: usize) -> u8
{ 
    board.neighbors_state(x, y, CellState::Hidden) 
}

fn update_bombs_number(board: &mut Board)
{
    board.ncells=0;
    for k in 1..=board.map_height.saturating_sub(2) {
        for j in 1..=board.map_width.saturating_sub(2) {
            if !board.cells[board.address(j, k)].mine
            {
                let mut bomb_count = 0;
                for (dx, dy) in NEIGHBORS
                {
                    let nj = j.wrapping_add_signed(dx);
                    let nk = k.wrapping_add_signed(dy);
                    if nj < 1 || nj > board.map_width - 2 {continue;}
                    if nk < 1 || nk > board.map_height - 2 {continue;}
                    if board.cells[board.address(nj, nk)].mine {bomb_count+=1;}
                }
                let address = board.address(j, k);
                board.cells[address].adjacent=bomb_count;
                if board.cells[address].state == CellState::Hidden && bomb_count!=0{board.ncells+=1;}
            }
        }
    }
}

fn guessfree_end(board: &mut Board) -> bool
{
    if board.ncells==0
    {
        board.reset(false);
        for k in 1..=board.map_height.saturating_sub(2)
        {
            for j in 1..=board.map_width.saturating_sub(2)
            {
                if board.cells[board.address(j, k)].state==CellState::Hidden && board.cells[board.address(j, k)].adjacent != 0 && !board.cells[board.address(j, k)].mine 
                {
                    board.ncells+=1;
                }
            }
        }
        return true;
    }
    false
}

fn wall_check(board: &mut Board, x: usize, y: usize) -> bool
{
    x < 1 || x > board.map_width - 2 || y < 1 || y > board.map_height - 2 || board.cells[board.address(x, y)].state != CellState::Hidden
}
