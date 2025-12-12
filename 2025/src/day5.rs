use std::{
    cmp::{max, min},
    ops::RangeInclusive,
};

use itertools::Itertools;

fn parse_range(line: &str) -> RangeInclusive<i64> {
    let digits: Vec<_> = line.split("-").map(|c| c.parse::<i64>().unwrap()).collect();
    RangeInclusive::new(digits[0], digits[1])
}

fn parse_input(lines: &str) -> (Vec<RangeInclusive<i64>>, Vec<i64>) {
    let ranges = lines
        .lines()
        .take_while(|line| !line.is_empty())
        .map(|line| parse_range(line))
        .collect();
    let ingredients = lines
        .lines()
        .skip_while(|line| !line.is_empty())
        .skip(1)
        .map(|line| line.parse::<i64>().unwrap())
        .collect();
    (ranges, ingredients)
}

pub fn calculate_part1(input: &str) -> usize {
    let (ranges, ingredients) = parse_input(input);
    ingredients
        .iter()
        .filter(|ingredient| ranges.iter().any(|range| range.contains(ingredient)))
        .count()
}

fn intersect(left: &RangeInclusive<i64>, right: &RangeInclusive<i64>) -> bool {
    left.contains(right.start())
        || left.contains(right.end())
        || right.contains(left.start())
        || right.contains(left.end())
}

fn union(left: &RangeInclusive<i64>, right: &RangeInclusive<i64>) -> RangeInclusive<i64> {
    if !intersect(left, right) {
        panic!("Cannot combine non intersecting ranges");
    }
    RangeInclusive::new(
        min(*left.start(), *right.start()),
        max(*left.end(), *right.end()),
    )
}

fn combine_range_list(ranges_input: Vec<RangeInclusive<i64>>) -> Vec<RangeInclusive<i64>> {
    let mut ranges = ranges_input.clone();
    let mut changed = true;
    while changed {
        changed = false;
        for i in 0..ranges.len() {
            for j in 0..ranges.len() {
                if i == j {
                    continue;
                }
                if intersect(&ranges[i], &ranges[j]) && ranges[i] != ranges[j] {
                    ranges[i] = union(&ranges[i], &ranges[j]);
                    changed = true;
                }
            }
        }
    }
    ranges.into_iter().unique().collect()
}

pub fn calculate_part2(input: &str) -> usize {
    let (ranges, _) = parse_input(input);
    let combined_ranges = combine_range_list(ranges);
    println!("Combined Ranges: {:?}", combined_ranges);
    combined_ranges
        .iter()
        .map(|range| range.end() - range.start() + 1)
        .sum::<i64>() as usize
}

#[cfg(test)]
mod tests {
    use crate::day5::*;

    #[test]
    fn test_parse_range() {
        for (expected, input) in [(1..=5, "1-5"), (2..=7, "2-7")] {
            assert_eq!(parse_range(input), expected);
        }
    }
    #[test]
    fn test_in_range() {
        for (expected, range, number) in [
            (true, 1..=5, 3),
            (false, 1..=5, 6),
            (true, 3..=7, 3),
            (true, 3..=7, 7),
            (false, 3..=7, 8),
            (false, 3..=7, 2),
        ] {
            assert_eq!(
                expected,
                range.contains(&number),
                "Expected {} in {:?} to be {}",
                number,
                range,
                expected
            );
        }
    }

    #[test]
    fn test_parse_input() {
        let input = "1-5\n2-7\n\n1\n5\n9";
        let ranges = vec![1..=5, 2..=7];
        let ingredients = vec![1, 5, 9];
        assert_eq!((ranges, ingredients), parse_input(input));
    }

    #[test]
    fn test_part_1() {
        let input = "3-5
10-14
16-20
12-18

1
5
8
11
17
32";

        assert_eq!(3, calculate_part1(input));
    }

    #[test]
    fn test_range_overlaps() {
        for (expected, left, right) in [
            (true, 1..=5, 5..=6),
            (false, 1..=5, 6..=7),
            (true, 3..=7, 1..=3),
            (true, 3..=7, 4..=5),
            (false, 3..=7, 1..=2),
            (false, 3..=7, 8..=9),
        ] {
            assert_eq!(
                expected,
                intersect(&left, &right),
                "{:?} n {:?} should be {}",
                left,
                right,
                expected
            );
            assert_eq!(
                expected,
                intersect(&right, &left),
                "{:?} n {:?} should be {}",
                right,
                left,
                expected
            );
        }
    }
    #[test]
    fn test_combine_range() {
        for (expected, left, right) in [(3..=7, 3..=5, 5..=7), (1..=5, 3..=5, 1..=3)] {
            assert_eq!(expected, union(&left, &right));
            assert_eq!(expected, union(&right, &left));
        }
    }

    #[test]
    #[should_panic]
    fn test_combine_invalid_range() {
        let left = 3..=5;
        let right = 103..=105;
        let expected = 3..=105;
        assert_eq!(expected, union(&left, &right));
    }

    #[test]
    fn test_combine_range_list() {
        assert_eq!(vec![1..=8], combine_range_list(vec![1..=3, 3..=5, 5..=8]));
        assert_eq!(vec![1..=8], combine_range_list(vec![3..=5, 1..=3, 5..=8]));
        assert_eq!(
            vec![1..=5, 6..=8],
            combine_range_list(vec![1..=3, 3..=5, 6..=8])
        );
        assert_eq!(
            vec![1..=2, 3..=5, 6..=8],
            combine_range_list(vec![1..=2, 3..=5, 6..=8])
        );
        assert_eq!(
            vec![1..=6, 8..=15, 17..=20],
            combine_range_list(vec![1..=5, 2..=4, 10..=13, 8..=15, 3..=6, 17..=20])
        );
        assert_eq!(
            vec![3..=5, 10..=20],
            combine_range_list(vec![3..=5, 10..=14, 16..=20, 12..=18])
        );
    }

    #[test]
    fn test_part_2() {
        let input = "3-5
10-14
16-20
12-18

1
5
8
11
17
32";

        assert_eq!(14, calculate_part2(input));
    }
}
