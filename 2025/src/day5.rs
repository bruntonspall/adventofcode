use std::ops::RangeInclusive;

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

pub fn calculate_part2(_input: &str) -> usize {
    0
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
}
