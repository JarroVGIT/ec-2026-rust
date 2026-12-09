ec::solution!(3);

#[allow(unused_variables)]
pub fn part_one(notes: &str) -> Option<String> {
    let result: usize = notes.lines().map(iso_to_dec).sum();
    Some(result.to_string())
}

fn iso_to_dec(line: &str) -> usize {
    let (left, right) = line.strip_prefix("ISO-").unwrap().split_once(" ").unwrap();
    let max_i = left.len() as u32;
    let left = left.chars().map(|c| c.to_digit(10).unwrap());
    let right = right.chars().map(|c| c.to_digit(10).unwrap());
    right
        .zip(left)
        .enumerate()
        .map(move |(i, (m, b))| (m * b.pow(max_i - 1 - i as u32)) as usize)
        .sum::<usize>()
}

fn correct_iso(line: &str) -> String {
    let (left, right) = line.strip_prefix("ISO-").unwrap().split_once(" ").unwrap();
    if left.len() == right.len() {
        line.to_string()
    } else {
        let mut new_left = String::with_capacity(right.len());
        let mut rev_left = left.chars().rev().cycle();
        for _ in 0..right.len() {
            new_left.push(rev_left.next().unwrap());
        }
        new_left = new_left.chars().rev().collect();
        format!("ISO-{} {}", new_left, right)
    }
}

#[allow(unused_variables)]
pub fn part_two(notes: &str) -> Option<String> {
    let result: usize = notes.lines().map(correct_iso).map(|l| iso_to_dec(&l)).sum();
    Some(result.to_string())
}

#[allow(unused_variables)]
pub fn part_three(notes: &str) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use ec::read_example_file;

    #[test]
    fn test_part_one() {
        let result = part_one(&read_example_file(3, 1));
        assert_eq!(result, Some(1478.to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&read_example_file(3, 2));
        assert_eq!(result, Some(1161463.to_string()));
    }

    #[test]
    fn test_part_three() {
        let result = part_three(&read_example_file(3, 3));
        assert_eq!(result, None);
    }
}
