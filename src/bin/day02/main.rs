use std::fs::read_to_string;
use std::time::Instant;

const RED_MAX: u32 = 12;
const GREEN_MAX: u32 = 13;
const BLUE_MAX: u32 = 14;

fn main() {
    let input = read_to_string("src/bin/day02/input.txt").unwrap();
    let input = input.trim();

    let now = Instant::now();
    let result = part1(input);
    let time = now.elapsed().as_micros();
    println!("Part 1: {result} , took {time} micros");

    let now = Instant::now();
    let result = part2(input);
    let time = now.elapsed().as_micros();
    println!("Part 2: {result} , took {time} micros");
}

fn part1(input: &str) -> u32 {
    let mut sum: u32 = 0;

    'line_loop: for (i, line) in input.lines().enumerate() {
        // Get the part after the colon
        let game = line.split(':').nth(1).expect("there is a : on every line").as_bytes();

        // Go over every character and find the numbers and colors
        let mut find_next_number = true;
        let mut current_number: u32 = 0;

        for c in game {
            if c.is_ascii_digit() {
                // Shift everything up and put this char in the units place
                current_number = current_number * 10 + (c - b'0') as u32;
                find_next_number = false;
            }
            else if find_next_number {
                // Keep looping until we find a number
                continue;
            }

            if c.is_ascii_lowercase() {
                // If the char is a letter, compare the current number
                // to the max number of the color that letter represents
                match *c {
                    b'r' => if current_number > RED_MAX { continue 'line_loop }
                    b'g' => if current_number > GREEN_MAX { continue 'line_loop }
                    b'b' => if current_number > BLUE_MAX { continue 'line_loop }
                    _ => ()
                };

                current_number = 0;
                find_next_number = true;
            }
        }

        sum += (i + 1) as u32
    }

    sum
}

fn part2(input: &str) -> u32 {
    let mut sum: u32 = 0;

    for line in input.lines() {
        // Get the part after the colon
        let game = line.split(':').nth(1).expect("there is a : on every line").as_bytes();

        let (mut min_r, mut min_g, mut min_b) = (0, 0, 0);

        // Go over every character and find the numbers and colors
        let mut find_next_number = true;
        let mut current_number: u32 = 0;

        for c in game {
            if c.is_ascii_digit() {
                // Shift everything up and put this char in the units place
                current_number = current_number * 10 + (c - b'0') as u32;
                find_next_number = false;
            }
            else if find_next_number {
                // Keep looping until we find a number
                continue;
            }

            if c.is_ascii_lowercase() {
                // If the char is a letter, set the min amount of
                // the color the letter represents to the max of
                // its current value and the new number
                match *c {
                    b'r' => min_r = min_r.max(current_number),
                    b'g' => min_g = min_g.max(current_number),
                    b'b' => min_b = min_b.max(current_number),
                    _ => ()
                };

                current_number = 0;
                find_next_number = true;
            }
        }

        sum += min_r * min_g * min_b;
    }

    sum
}
