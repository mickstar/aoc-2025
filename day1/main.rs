use common::read_file;

fn solve_part1(input: &[String]) -> i32 {
    let vectors: Vec<i32> = input.iter().map(|s| parse_line(s)).collect();

    let mut value = 50;
    let mut zero_count: i32 = 0;
    println!("The dial starting point is : {}", value);
    for vector in vectors {
        value += vector;
        value = value % 100;
        if value == 0 {
            zero_count += 1;
        }
        println!("The dial moved to: {}, Vector: {}", value, vector);

    }
    return zero_count
}

fn parse_line(line: &String) -> i32 {
    let number: i32 = line[1..].parse().unwrap();
    if line.starts_with('L') {
        return -number;
    }
    if !line.starts_with('R') {
        panic!("Invalid line: {}", line);
    }
    return number;
}

fn solve_part2(input: &[String]) -> i32 {
    let vectors: Vec<i32> = input.iter().map(|s| parse_line(s)).collect();

    let mut value = 50;
    let mut zero_count: i32 = 0;
    println!("The dial starting point is : {}", value);
    for vector in vectors {
        let prev_value = value;
        value += vector;

        let h = value / 100;
        let l = value % 100;

        zero_count += h.abs();

        if value == 0 || (prev_value > 0 && value < 0) || (prev_value < 0 && value > 0) {
            zero_count += 1;
        }

        value = l;
        println!("The dial moved to: {}, Vector: {}", value, vector);

    }
    return zero_count
}

fn main() {
    let input = read_file("day1/input.txt");
    // let input = read_file("day1/sample.txt");
    println!("Part 1: {}", solve_part1(&input));
    // 6520 too low.
    // 6711 is wrong.
    // 7382 too high.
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
    fn test_part2_simple_positive() {
        // 50 + 50 = 100. Should trigger zero count?
        // Logic: 100 / 100 = 1. zero_count += 1. value becomes 0.
        let input = vec!["R50".to_string()];
        assert_eq!(solve_part2(&input), 1);
    }

    #[test]
    fn test_part2_simple_negative() {
        // 50 - 60 = -10.
        // Should trigger zero count because we passed 0.
        let input = vec!["L60".to_string()];
        assert_eq!(solve_part2(&input), 1);
    }

    #[test]
    fn test_part2_multiple_wraps() {
        // 50 + 250 = 300.
        // 300 / 100 = 3. zero_count += 3.
        let input = vec!["R250".to_string()];
        assert_eq!(solve_part2(&input), 3);
    }

    #[test]
    fn test_part2_sample() {
        let input = vec![
            "L68".to_string(),
            "L30".to_string(),
            "R48".to_string(),
            "L5".to_string(),
            "R60".to_string(),
            "L55".to_string(),
            "L1".to_string(),
            "L99".to_string(),
            "R14".to_string(),
            "L82".to_string(),
        ];
        // We don't know the exact expected value yet, but this allows us to run it.
        // Assuming some value or just printing it.
        let result = solve_part2(&input);
        println!("Sample result: {}", result);
    }

}
