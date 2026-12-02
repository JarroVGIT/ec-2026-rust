ec::solution!(1);

#[allow(unused_variables)]
pub fn part_one(notes: &str) -> Option<String> {
    // Idea: take the isqrt of outpost, if its square is the same as
    // the output it was a perfect match, otherwise take that isqrt and
    // add 1, calculate the difference.
    let answer: u64 = notes
        .trim()
        .split(',')
        .map(|n| n.parse::<u64>().unwrap())
        .map(|n| {
            let root = n.isqrt();
            if root * root == n {
                0
            } else {
                (root + 1).pow(2) - n
            }
        })
        .sum();

    Some(answer.to_string())
}

#[allow(unused_variables)]
pub fn part_two(notes: &str) -> Option<String> {
    // The required pine cones are always a multiple of 4, starting from 8.
    // that is because the cones required is always n^2 - (n-2)^2, so each
    // next n takes 4 more pine cones (visually: the corners).
    let answer: u64 = notes
        .trim()
        .split(',')
        .map(|n| n.parse::<u64>().unwrap())
        .map(|n| n.next_multiple_of(4).max(8) - n)
        .sum();

    Some(answer.to_string())
}

#[allow(unused_variables)]
pub fn part_three(notes: &str) -> Option<String> {
    // Basically the same as 1, but now with more conditions?
    let answer: u64 = notes
        .trim()
        .split(',')
        .map(|n| n.parse::<u64>().unwrap())
        .map(|n| {
            // Smallest odd side >= 3 whose square exceeds n.
            // `| 1` cahnges an even number to the next odd, but
            // keeps an odd number as-is.
            let side = ((n.isqrt() + 1) | 1).max(3);
            side * side - 1 - n
        })
        .sum();

    Some(answer.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ec::read_example_file;

    #[test]
    fn test_part_one() {
        let result = part_one(&read_example_file(1, 1));
        assert_eq!(result, Some(11.to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&read_example_file(1, 2));
        assert_eq!(result, Some(9.to_string()));
    }

    #[test]
    fn test_part_three() {
        let result = part_three(&read_example_file(1, 3));
        assert_eq!(result, Some(61.to_string()));
    }
}
