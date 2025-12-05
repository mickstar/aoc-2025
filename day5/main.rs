use common::read_file;

type Range = (u64, u64);

fn read_ranges(input: &[String]) -> Vec<Range> {
    let mut ranges = vec![];
    for line in input {
        if line == "" {
            break;
        }
        let (left, right) = line.split_once('-').unwrap();
        ranges.push((left.parse().unwrap(), right.parse().unwrap()));
    }
    ranges
}

fn read_numbers(input: &[String]) -> Vec<u64> {
    let mut numbers = vec![];

    let index_of_numbers = input.iter().position(|line| line == "").unwrap();

    for line in input.iter().skip(index_of_numbers + 1) {
        numbers.push(line.parse().unwrap());
    }
    numbers
}

fn in_range(range: Range, number: u64) -> bool {
    range.0 <= number && number <= range.1
}

fn solve_part1(input: &[String]) -> u64 {
    let ranges = read_ranges(input);
    let numbers = read_numbers(input);

    let mut count = 0;
    for number in numbers {
        for range in &ranges {
            if in_range(*range, number) {
                count += 1;
                break;
            }
        }
    }
    count
}

fn solve_part2(input: &[String]) -> u64 {
    let ranges = read_ranges(input);

    let mut range_queue = std::collections::VecDeque::from(ranges);

    let mut processed_ranges: Vec<Range> = Vec::new();

    while !range_queue.is_empty() {
        let range = range_queue.pop_front().unwrap();
        // first we determine if there exists any ranges in processed_ranges that overlap with the current range
        // if there is we extend the overlapping range to include the current range
        // otherwise we add our new range to the processed_ranges

        println!("Processing range {:?}", range);

        let mut found = false;
        
        for processed_range in &mut processed_ranges {
            if processed_range.0 == 0 && processed_range.1 == 0 {
                continue;
            }
            println!("Checking processed range {:?}", processed_range);
            if is_overlap(range, *processed_range) {
                let merged_range = merge_ranges(range, *processed_range);
                range_queue.push_back(merged_range);
                *processed_range = (0,0);
                // need to remove last processed_range
                found = true;
                break;
            }
        }
        if !found {
            processed_ranges.push(range);
        }

        println!("{:?}", &processed_ranges);
    }


    let mut total = 0;
    for range in processed_ranges {
        if range.0 == 0 && range.1 == 0 {
            continue;
        }
        total += (range.1 - range.0) + 1;
    }
    total
}

fn merge_ranges(range1: Range, range2: Range) -> Range {
    println!("Merging ranges {:?} and {:?}", range1, range2);
    (range1.0.min(range2.0), range1.1.max(range2.1))
}

fn is_overlap(range: Range, p_range: Range) -> bool {
    if range.0 == 0 && range.1 == 0 {
        return false;
    }

    if range.0 >= p_range.0 && range.0 <= p_range.1 {
        return true;
    } 
    if p_range.0 > range.0 && p_range.0 < range.1 {
        return true;
    }

    if range.1 >= p_range.0 && range.1 <= p_range.1 {
        return true;
    }
    if p_range.1 > range.0 && p_range.1 < range.1 {
        return true;
    }

    false
}

fn main() {
    let input = read_file("day5/input.txt");
    println!("Part 1: {}", solve_part1(&input));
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
