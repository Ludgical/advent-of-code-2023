use std::ops::RangeInclusive;
use advent_of_code_2023::{input, time, time_part};

fn part1(grid: &Vec<&[u8]>) -> u64 {
    let mut sum = 0;

    for y in 0..grid.len() {
        let row = &grid[y];

        let mut x = 0;

        while x < row.len() {
            // If the char is not a digit, check the next char
            if !row[x].is_ascii_digit() {
                x += 1;
                continue
            }

            let num_end = get_end_of_number(row, x);

            // Check if there is a symbol next to the number
            let x_range = expand_range(x, num_end, row.len() - 1);
            let y_range = expand_range(y, y, grid.len() - 1);

            let is_part_number = x_range.clone().any(|x| {
                y_range.clone().any(|y| {
                    let c = grid[y][x];
                    c != b'.' && !c.is_ascii_digit()
                })
            });

            // If there was a symbol, add the number to the sum
            if is_part_number {
                sum += get_number(row, x);
            }

            // Keep looking for numbers in the row
            x = num_end + 2;
        }
    }

    sum
}

fn part2(grid: &Vec<&[u8]>) -> u64 {
    let mut sum = 0;

    for y in 0..grid.len() {
        let row = &grid[y];

        for x in 0..row.len() {
            // If the char is not an *, check the next char
            if row[x] != b'*' {
                continue
            }

            // Find all the digits around the gear
            let x_range = expand_range(x, x, row.len() - 1);
            let y_range = expand_range(y, y, grid.len() - 1);

            let digits = y_range.flat_map(|y| {
                x_range.clone().filter_map(move |x| {
                    grid[y][x].is_ascii_digit().then_some((x, y))
                })
            });

            // Find the starts of the numbers each digit is a part of
            let mut number_starts = Vec::new();

            for (x, y) in digits {
                let start = (get_start_of_number(&grid[y], x), y);

                if !number_starts.contains(&start) {
                    number_starts.push(start);
                }
            }

            // If there are 2 numbers, add the product of them to the sum
            if number_starts.len() == 2 {
                sum += number_starts.iter().map(|&(start, y)| {
                    get_number(&grid[y], start)
                }).product::<u64>();
            }
        }
    }

    sum
}

/// Gets the index of the end of the number that has a digit at the index
fn get_end_of_number(row: &[u8], digit_index: usize) -> usize {
    let mut end = digit_index;
    while end + 1 < row.len() && row[end + 1].is_ascii_digit() {
        end += 1;
    }
    end
}

/// Gets the index of the start of the number that has a digit at the index
fn get_start_of_number(row: &[u8], digit_index: usize) -> usize {
    let mut start = digit_index;
    while start > 0 && row[start - 1].is_ascii_digit() {
        start -= 1;
    }
    start
}

/// Gets the number that starts at start in the row
fn get_number(row: &[u8], start: usize) -> u64 {
    let mut num = 0;
    let mut x = start;
    while x < row.len() && row[x].is_ascii_digit() {
        num *= 10;
        num += (row[x] - b'0') as u64;
        x += 1;
    }
    num
}

/// Expands the range one to the left and one to the right, if possible
fn expand_range(start: usize, end: usize, max: usize) -> RangeInclusive<usize> {
    start.saturating_sub(1)..=(end + 1).min(max)
}

fn get_input(input: &str) -> Vec<&[u8]> {
    input.lines().map(|line| line.as_bytes()).collect()
}

fn main() {
    let input = input!("input.txt");
    let input = &time("Parse input", || get_input(&input));
    time_part(1, || part1(input));
    time_part(2, || part2(input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_1() {
        let input = input!("test1.txt");
        let input = &get_input(&input);
        assert_eq!(part1(input), 4361);
    }

    #[test]
    fn test_part2_1() {
        let input = input!("test1.txt");
        let input = &get_input(&input);
        assert_eq!(part2(input), 467835);
    }
}
