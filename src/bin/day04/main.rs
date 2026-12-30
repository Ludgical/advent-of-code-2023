use advent_of_code_2023::{input, time, time_part};

fn part1(matches: &[u32]) -> u32 {
    matches.iter().map(|&m| {
        if m == 0 {
            // If there are no matches, add 0
            0
        } else {
            // If there are matches, add 2 ^ (m - 1)
            1 << (m - 1)
        }
    }).sum()
}

fn part2(matches: &[u32]) -> u32 {
    // The amount of each card we have, we start with one of each
    let mut copies = vec![1; matches.len()];

    for i in 0..matches.len() {
        // The amount of winning numbers on the current card
        let winning = matches[i] as usize;
        // The amount of copies of the current card we have
        let card_amount = copies[i];

        // The range of cards that will be copied
        let start = i + 1;
        let end = (i + winning).min(matches.len() - 1);

        // Since every card gives one copy of each card in the range,
        // we will get card_amount new copies of each card
        for copy_count in copies[start..=end].iter_mut() {
            *copy_count += card_amount;
        }
    }

    copies.iter().sum::<usize>() as u32
}

fn get_input(input: &str) -> Vec<u32> {
    input.lines().map(|line| {
        let mut iter = line.split_whitespace();
        iter.next(); // Skip "Card"
        iter.next(); // Skip "x:"

        // The numbers on the card
        let mut numbers: Vec<u32> = Vec::new();

        // Add numbers until we reach '|'
        loop {
            let next = iter.next().unwrap();
            if next != "|" {
                numbers.push(next.parse().unwrap());
            } else {
                break;
            }
        }

        // The winning numbers on the card
        let mut winning: Vec<u32> = Vec::new();

        // Add all the remaining numbers
        loop {
            let next = iter.next();
            if let Some(next) = next {
                winning.push(next.parse().unwrap());
            } else {
                break;
            }
        }

        // Get the amount of numbers that are winning
        numbers.iter().filter(|n| winning.contains(n)).count() as u32
    }).collect()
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
        assert_eq!(part1(input), 13);
    }

    #[test]
    fn test_part2_1() {
        let input = input!("test1.txt");
        let input = &get_input(&input);
        assert_eq!(part2(input), 30);
    }
}
