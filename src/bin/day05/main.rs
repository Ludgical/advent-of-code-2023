use std::cmp::{max, min};
use advent_of_code_2023::{input, time, time_part};

#[derive(Copy, Clone)]
struct Range {
    start: i64,
    end: i64
}

impl Range {
    fn contains(&self, other: i64) -> bool {
        other >= self.start && other <= self.end
    }
}

struct Conversion {
    range: Range,
    diff: i64
}

fn part1(seeds: &Vec<i64>, conversion_maps: &Vec<Vec<Conversion>>) -> i64 {
    let mut min_location = i64::MAX;

    for &seed in seeds {
        let mut current = seed;

        // Check every map and convert the current number
        // to the next number according to the map
        'maps: for conversion_map in conversion_maps {
            // Check every conversion
            for conversion in conversion_map {
                // If the conversion affects the current number,
                // add the diff of the conversion and check the next map
                if conversion.range.contains(current) {
                    current = current + conversion.diff;
                    continue 'maps;
                }
            }
            // If no conversion affects the current number,
            // the number stays the same
        }

        min_location = min(min_location, current);
    }

    min_location
}

fn part2(seeds: &Vec<i64>, conversion_maps: &Vec<Vec<Conversion>>) -> i64 {
    // Convert the seeds into ranges
    let seed_ranges = seeds.chunks(2).map(|chunk| {
        Range { start: chunk[0], end: chunk[0] + chunk[1] - 1 }
    });

    let mut min_location = i64::MAX;

    for seed_range in seed_ranges {
        // Every value that needs to be converted
        let mut current = vec![seed_range];

        for conversion_map in conversion_maps {
            // Every value you can reach from the values in 'ranges'
            let mut new_ranges = Vec::new();

            for range in current {
                // The parts of the range that don't overlap with any conversion
                let mut no_overlap = vec![range];

                for conversion in conversion_map {
                    // Get the part the is in both range and conversion.range
                    // If nothing overlaps, check the next conversion
                    let Some(overlap) = get_overlapping(&range, &conversion.range)
                    else { continue; };

                    // Add the diff to every value in the overlapping part
                    // and add the new range to 'new_ranges'
                    let new = Range {
                        start: overlap.start + conversion.diff,
                        end: overlap.end + conversion.diff
                    };
                    new_ranges.push(new);

                    // Remove the overlapping part from the parts that don't overlap
                    remove_range(&mut no_overlap, overlap);
                }

                // Add every non-empty range that doesn't overlap
                // with any conversion to 'new_ranges'
                for &range in no_overlap.iter().filter(|r| r.end >= r.start ) {
                    new_ranges.push(range);
                }
            }

            // Check the next map using the new ranges
            current = new_ranges;
        }

        // Get the lowest value in the ranges
        let new_min = current.iter().min_by_key(|r| r.start).unwrap().start;
        min_location = min(min_location, new_min);
    }

    min_location
}

/// Returns a range of the values that are in both ranges, None if the range is empty
fn get_overlapping(range1: &Range, range2: &Range) -> Option<Range> {
    let range = Range {
        start: max(range1.start, range2.start),
        end: min(range1.end, range2.end)
    };
    (range.start <= range.end).then_some(range)
}

/// Removes the values in 'overlap' from the 'no_overlap' vector
fn remove_range(no_overlap: &mut Vec<Range>, overlap: Range) {
    let range_to_split_index = no_overlap.iter().position(|r|
        overlap.start >= r.start && overlap.end <= r.end).unwrap();
    let range_to_split = no_overlap[range_to_split_index];

    let split1 = Range { start: range_to_split.start, end: overlap.start - 1 };
    let split2 = Range { start: overlap.end + 1, end: range_to_split.end };

    no_overlap[range_to_split_index] = split1;
    no_overlap.push(split2);
}

fn get_input(input: &str) -> (Vec<i64>, Vec<Vec<Conversion>>) {
    // Split at \n\n
    let mut input = input.split("\n\n").map(|s| {
        &s.split(':').nth(1).unwrap()[1..]
    });

    let seeds = input.next().unwrap().split(' ').map(|seed| {
        seed.parse::<i64>().unwrap()
    }).collect::<Vec<_>>();

    let conversion_maps = input.map(|conversions| {
        conversions.lines().map(|line| {
            let mut values = line.split(' ')
                .map(|value| value.parse::<i64>().unwrap());

            let mapped = values.next().unwrap();
            let start = values.next().unwrap();
            let length = values.next().unwrap();
            let end = start + length - 1;

            Conversion {
                range: Range { start, end },
                diff: mapped - start
            }
        }).collect::<Vec<_>>()
    }).collect::<Vec<_>>();

    (seeds, conversion_maps)
}

fn main() {
    let input = input!("input.txt");
    let (seeds, conversion_maps) = &time("Parse input", || get_input(&input));
    time_part(1, || part1(seeds, conversion_maps));
    time_part(2, || part2(seeds, conversion_maps));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_1() {
        let input = input!("test1.txt");
        let (seeds, conversion_maps) = &get_input(&input);
        assert_eq!(part1(seeds, conversion_maps), 35);
    }

    #[test]
    fn test_part2_1() {
        let input = input!("test1.txt");
        let (seeds, conversion_maps) = &get_input(&input);
        assert_eq!(part2(seeds, conversion_maps), 46);
    }
}
