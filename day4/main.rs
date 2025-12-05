use common::read_file;

#[derive(PartialEq)]
enum Cell {
    Empty,
    Roll,
    RollMarkedForRemoval,
}
impl Cell {
    fn is_roll(&self) -> bool {
        match self {
            Cell::Roll => true,
            Cell::RollMarkedForRemoval => true,
            Cell::Empty => false,
        }
    }

    fn to_string(&self) -> String {
        match self {
            Cell::Roll => "@".to_string(),
            Cell::RollMarkedForRemoval => "X".to_string(),
            Cell::Empty => ".".to_string(),
        }
    }
}

type Grid = Vec<Vec<Cell>>;

fn solve_part1(input: &[String]) -> u64 {
    let grid = read_grid(input);
    print_grid(&grid);

    let mut total = 0;
    for x in 0..grid.len() {
        for y in 0..grid[0].len() {
            if grid[y][x].is_roll() {
                let count = count_rolls_around(&grid, x as i64, y as i64);
                if count < 4 {
                    println!("Got count {} at x {} y {}", count, x, y);
                    total += 1;
                }
            }
        }
    }
    total
}

fn solve_part2(input: &[String]) -> u64 {
    let mut grid = read_grid(input);
    augment_grid_with_moveable(&mut grid);

    let mut count = 0;

    while has_removable_rolls(&grid) {
        count += remove_all_marked_rolls(&mut grid);
        augment_grid_with_moveable(&mut grid);
    }

    print_grid(&grid);

    count.try_into().unwrap()
}

fn count_rolls_around(grid: &Grid, x: i64, y: i64) -> u64 {
    let mut count = 0;

    let max_x = grid[0].len() as i64;
    let max_y = grid.len() as i64;

    for yd in -1..=1 {
        for xd in -1..=1 {
            if xd == 0 && yd == 0 {
                continue;
            }
            let nx = x + xd;
            let ny = y + yd;
            if nx >= 0 && nx < max_x && ny >= 0 && ny < max_y {
                if grid[ny as usize][nx as usize].is_roll() {
                    count += 1;
                }
            }
        }
    }
    count
}

fn augment_grid_with_moveable(grid: &mut Grid) {
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            if grid[y][x] == Cell::Roll && count_rolls_around(grid, x as i64, y as i64) < 4 {
                grid[y][x] = Cell::RollMarkedForRemoval;
            }
        }
    }
}

fn has_removable_rolls(grid: &Grid) -> bool {
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            if grid[y][x] == Cell::RollMarkedForRemoval {
                return true;
            }
        }
    }
    false
}

fn remove_all_marked_rolls(grid: &mut Grid) -> i64 {
    let mut count = 0;
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            if grid[y][x] == Cell::RollMarkedForRemoval {
                grid[y][x] = Cell::Empty;
                count += 1;
            }
        }
    }
    count
}

// returns a grid of bools where true indicates there is a roll of paper.
fn read_grid(input: &[String]) -> Grid {
    let mut grid = Vec::new();
    for line in input {
        let mut row = Vec::new();
        for c in line.chars() {
            match c {
                '@' => row.push(Cell::Roll),
                '.' => row.push(Cell::Empty),
                _ => panic!("Invalid char"),
            }
        }
        grid.push(row);
    }
    grid
}

fn print_grid(grid: &Grid) {
    for row in grid {
        for cell in row {
            print!("{}", cell.to_string())
        }
        println!();
    }
}

fn main() {
    let input = read_file("day4/input.txt");
    // let input = read_file("day4/input.txt");
    // println!("Part 1: {}", solve_part1(&input));
    println!("Part 2: {}", solve_part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = vec![];
        assert_eq!(solve_part1(&input), 0);
    }

    #[test]
    fn test_part2() {
        let input = vec![];
        assert_eq!(solve_part2(&input), 0);
    }
}
