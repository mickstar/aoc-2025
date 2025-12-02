use common::read_file;

fn solve_part1(input: &[String]) -> u64 {
    let ids = parse_input(input);

    let mut total: u64 = 0;
    for id_range in ids {
        for id in id_range.0..(id_range.1 + 1) {
            if !is_valid_id_part_1(id) {
                total = total + id;
                println!("Invalid id: {}", id);
            }
        }
    }
    return total;
}

fn is_valid_id_part_1(id: u64) -> bool {
    let s = id.to_string();
    if s.len() % 2 == 1 {
        return true;
    }
    if s[0..s.len()/2] == s[s.len()/2..s.len()] {
        return false;
    }
    return true;
}


fn solve_part2(input: &[String]) -> u64 {
    let ids = parse_input(input);

    let mut total: u64 = 0;
    for id_range in ids {
        for id in id_range.0..(id_range.1 + 1) {
            if !is_valid_id_part_2(id) {
                total = total + id;
                println!("Invalid id: {}", id);
            }
        }
    }
    return total;
}

fn check_for_repeating_id(id: u64, group_size: usize) -> bool {
    let s = id.to_string();
    if s.len() % group_size != 0 {
        return false;
    }


    let mut groups: Vec<String> = Vec::new();
    for i in 0..s.len() / group_size {
        groups.push(s[i*group_size..(i+1)*group_size].to_string());
    }

    return groups.first().map_or(true, |first| {
        groups.iter().all(|s| s == first)
    });
}

fn is_valid_id_part_2(id: u64) -> bool {
    let s = id.to_string();

    let max_group_size = s.len() / 2;
    for i in 1..max_group_size+1 {
        if check_for_repeating_id(id, i) {
            return false;
        }
    }
    return true;
}

fn parse_input(input: &[String]) -> Vec<(u64, u64)> {
    input
        .join(",")
        .split(',')
        .map(|s| {
            let (a, b) = s.split_once('-').unwrap();
            (a.parse::<u64>().unwrap(), b.parse::<u64>().unwrap())
        })
        .collect()
}


fn main() {
    // let input = read_file("day2/sample.txt");
    let input = read_file("day2/input.txt");
    println!("Part 1: {}", solve_part1(&input));
    // 587091506032627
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
