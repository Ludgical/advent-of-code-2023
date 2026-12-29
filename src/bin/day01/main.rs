use std::collections::HashMap;
use std::fs::read_to_string;
use std::time::Instant;

fn main() {
    let input = read_to_string("src/bin/day01/input.txt").unwrap();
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

fn part1(input: &str) -> u64 {
    let mut sum = 0;

    for line in input.lines() {
        let bytes = line.as_bytes();

        // Get the first digit, start to end
        let first_num = bytes.iter().find(|b| b.is_ascii_digit()).unwrap();
        let first_num = first_num - b'0';

        // Get the last digit, end to start
        let last_num = bytes.iter().rfind(|b| b.is_ascii_digit()).unwrap();
        let last_num = last_num - b'0';

        sum += (first_num * 10 + last_num) as u64;
    }

    sum
}

fn part2(input: &str) -> u64 {
    let numbers: HashMap<&str, u8> = HashMap::from([
        ("one", 1), ("two", 2), ("three", 3),
        ("four", 4), ("five", 5), ("six", 6),
        ("seven", 7), ("eight", 8), ("nine", 9)]);
    let rev_numbers: HashMap<&str, u8> = HashMap::from([
        ("eno", 1), ("owt", 2), ("eerht", 3),
        ("ruof", 4), ("evif", 5), ("xis", 6),
        ("neves", 7), ("thgie", 8), ("enin", 9)
    ]);

    let mut sum = 0;

    for line in input.lines() {
        let rev_line: String = line.as_bytes()
            .iter().rev()
            .map(|b| *b as char).collect();

        // Get the first number in the line
        let first_num = get_first_number(&line, &numbers);
        // The same as getting the first number, but the line is reversed.
        // This means the numbers will be reversed too,
        // so I use a second hash map with reversed numbers
        let last_num = get_first_number(&rev_line, &rev_numbers);

        sum += (first_num * 10 + last_num) as u64;
    }

    sum
}

fn get_first_number(line: &str, numbers: &HashMap<&str, u8>) -> u8 {
    for (i, c) in line.as_bytes().iter().enumerate() {

        // Check if the character is a digit
        if c.is_ascii_digit() {
            return c - b'0';
        }

        // Check if any substring ending at i
        // with a length of 1..=5 is a number
        let end = i;
        for start in i.saturating_sub(4)..=i {
            let substr = &line[start..=end];
            if let Some(num) = numbers.get(substr) {
                return *num;
            }
        }
    }

    panic!()
}
