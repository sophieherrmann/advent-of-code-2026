use std::fs;

pub fn run() {
    let input = fs::read_to_string("data/three/input.txt").unwrap();
    let data = get_data(input);

    let count = find_squares(&data, true);
    println!("Count squares is {count}");
}

fn get_data(input: String) -> Vec<Vec<bool>> {
    input
        .lines()
        .map(|line| line
            .chars()
            .map(|c| c == '#')
            .collect())
        .collect()
}

fn get_corners(data: &Vec<Vec<bool>>) -> Vec<Corner> {
    data
        .iter()
        .enumerate()
        .flat_map(|(ri, row)| row
            .iter()
            .enumerate()
            .filter(|(_, col)| **col)
            .map(move |(ci, _)| Corner { row: ri as u32, column: ci as u32 })
        )
        .collect()
}

#[derive(Debug)]
struct Corner {
    row: u32,
    column: u32,
}

impl Corner {
    fn is_straight_option(&self, other: &Corner) -> bool {
        self.column < other.column && self.row == other.row
    }
    
    fn is_tilted_option(&self, other: &Corner) -> bool {
        self.column < other.column && self.row >= other.row
    }

    fn shift_down(&self, shift: &Shift) -> Corner {
        Corner {
            row: self.row + shift.column,
            column: self.column + shift.row,
        }
    }

    fn has_data(&self, data: &Vec<Vec<bool>>) -> bool {
        match data.get(self.row as usize) {
            Some(row) => {
                match row.get(self.column as usize) {
                    Some(elem) => *elem,
                    None => false,
                }
            },
            None => false,
        }
    }
}

#[derive(Debug)]
struct Shift {
    row: u32,
    column: u32,
}

impl Shift {
    fn from_corners(upleft: &Corner, upright: &Corner) -> Shift {
        let row = upleft.row - upright.row;  // self >= other
        let column = upright.column - upleft.column;  // self < other
        Shift { row, column }
    }
}


fn is_square(data: &Vec<Vec<bool>>, upleft: &Corner, upright: &Corner, tilted: bool) -> bool {
    if tilted && !upleft.is_tilted_option(upright) {
        return false
    }
    if !tilted && !upleft.is_straight_option(upright) {
        return false
    }
    
    let shift = Shift::from_corners(upleft, upright);

    let lowleft = upleft.shift_down(&shift);
    let lowright = upright.shift_down(&shift);
    
    lowleft.has_data(data) && lowright.has_data(data)
}



fn find_squares(data: &Vec<Vec<bool>>, tilted: bool) -> u32 {
    let corners = get_corners(data);
    corners
        .iter()
        .map(|start| corners
            .iter()
            .filter(|option| is_square(data, start, option, tilted))
            .map(|_| 1 as u32)
            .sum::<u32>()
        )
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use test_case::test_case;

    #[test_case("\
#######
#######
#######
#######
#######
#######
#######", 196)]
    #[test_case("\
#.###
.##.#
##.##
.#.#.
.##.#", 5)]
    #[test_case("\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#", 6)]
    #[test_case("\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..", 6)]
    #[test_case("\
..#..
.....
#...#
.....
..#..", 1)]
    fn test_count_squares(input: &str, expected: u32) {
        let input = String::from(input);
        let data = get_data(input);

        let result = find_squares(&data, true);
        assert_eq!(result, expected);
    }
}