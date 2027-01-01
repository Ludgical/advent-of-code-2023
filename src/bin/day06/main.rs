use advent_of_code_2023::{input, time, time_part};

fn part1(lists: &[&str]) -> u64 {
    // Convert every number in each string into u64s
    let mut lists = lists.iter().map(|l|
        l.split_whitespace()
        .map(|n| n.parse::<f64>().unwrap())
        .collect::<Vec<_>>()
    );

    // Get the times and distances
    let (times, distances) = (
        lists.next().unwrap(),
        lists.next().unwrap()
    );

    // Solve each race and multiply the results
    (0..times.len()).map(|i| solve(times[i], distances[i])).product()
}

fn part2(lists: &[&str]) -> u64 {
    // Remove the spaces in each string and
    // convert the whole number into a u64
    let mut numbers = lists.iter().map(|l|
        l.replace(" ", "").parse::<f64>().unwrap()
    );

    // Get the time and distance
    let (time, distance) = (
        numbers.next().unwrap(),
        numbers.next().unwrap()
    );

    solve(time, distance)
}

fn solve(t: f64, d: f64) -> u64 {
    // How long you need to press the button to match the record
    let match_record = (t - (t * t - 4.0 * d).sqrt()) / 2.0;

    // The minimum and maximum amount of milliseconds
    // you can press the button to beat the record
    let min_press_time = match_record.floor() as u64 + 1;
    let max_press_time = t as u64 - min_press_time;

    // Multiply the product by the amount of values
    // between 'min_press_time' and 'max_press_time'
    max_press_time - min_press_time + 1
}

fn get_input(input: &str) -> Vec<&str> {
    input.lines().map(|l| l.split_once(':').unwrap().1.trim_start()).collect()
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
        assert_eq!(part1(input), 288);
    }

    #[test]
    fn test_part2_1() {
        let input = input!("test1.txt");
        let input = &get_input(&input);
        assert_eq!(part2(input), 71503);
    }
}
