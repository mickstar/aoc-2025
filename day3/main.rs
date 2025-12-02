use common::read_file;

fn solve_part1(_input: &[String]) -> u64 {
    // each line is a list of numbers

    // take the highest number k, between 0-n-1
    // take highest number between k+1 and n

    let mut total: u64 = 0;
    for line in _input {
        let line = line.trim();
        let k = get_index_for_highest_up_to_with_k_left(line, 0, 1);
        if k + 1 >= line.len() {
            panic!("error")
        }
        let l = highest_up_to(line, k+1, 0);
        total = total + to_number(line, k, l) as u64;

        println!("For line {} got {}", line, to_number(line, k, l));
    }
    return total;
}

fn to_number(s: &str, a: usize, b: usize) -> usize {
    let n1 = s.as_bytes()[a] - '0' as u8;
    let n2 = s.as_bytes()[b] - '0' as u8;
    return (n1 * 10 + n2) as usize;
}

fn highest_up_to(s: &str, start: usize, end: usize) -> usize {
    let bytes = s.as_bytes();

    let mut best_digit = 0u8;
    let mut best_idx = start;
    let mut found = false;

    for i in start..end {
        let d = bytes[i] - b'0';
        if !found || d > best_digit {
            best_digit = d;
            best_idx = i;
            found = true;
        }
    }

    best_idx
}

fn solve_part2(_input: &[String]) -> u64 {
    // each line is a list of numbers

    // take the highest number k, between 0-n-1
    // take highest number between k+1 and n

    let mut total: u64 = 0;

    for line in _input {
        let mut digits: u64 = 0;
        let line = line.trim();
        let mut last = 0;
        for i in 0..12 {
            let k = get_index_for_highest_up_to_with_k_left(line, last, 11-i);
            digits = digits * 10 + (line.as_bytes()[k] as u64 - b'0' as u64);
            last = k + 1;
        }

        println!("For line {} got {}", line, digits);
        total += digits
    }
    return total;
}

fn get_index_for_highest_up_to_with_k_left(line: &str, start: usize, k: usize) -> usize {
    return highest_up_to(line, start, line.len()-k)
}


fn main() {
    let input = read_file("day3/input.txt");
    // let input = read_file("day3/sample.txt");
    // 17323 too low
    println!("Part 1: {}", solve_part1(&input));
    // 173532612395671 too low.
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
