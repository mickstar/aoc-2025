use common::read_file;

fn solve_part1(_input: &[String]) -> u64 {
    // TODO: Implement part 1
    0
}

fn solve_part2(_input: &[String]) -> u64 {
    // TODO: Implement part 2
    0
}

fn main() {
    let input = read_file("day11/input.txt");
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
