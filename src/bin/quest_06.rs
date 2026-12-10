use std::collections::{HashMap, HashSet, VecDeque};

use itertools::Itertools;

ec::solution!(6);

#[allow(unused_variables)]
pub fn part_one(notes: &str) -> Option<String> {
    let ingredients: HashMap<&str, Vec<&str>> = notes.lines().map(|line| {
        let (key, ingr) = line.split_once(':').unwrap();
        (key, ingr.split(',').collect())
    }).collect();
    let seen = uses(&ingredients, "NULL");
    Some((seen.len() - 1).to_string()) // -1 because of NULL being in there as well.
}

#[allow(unused_variables)]
pub fn part_two(notes: &str) -> Option<String> {
    let mut rev_ingredients: HashMap<&str, Vec<&str>> = HashMap::new();
    for line in notes.lines() {
        let (key, ingr) = line.split_once(':').unwrap();
        for ing in ingr.split(',') {
            rev_ingredients.entry(ing).or_default().push(key);
        }
    }
    let seen = uses(&rev_ingredients, "NULL");
    Some((seen.len() - 1).to_string()) // -1 because of NULL being in there as well.
}

fn uses<'a>(ingredients: &HashMap<&'a str, Vec<&'a str>>, main_ingredient: &'a str) -> HashSet<&'a str> {
    let mut seen = HashSet::new();
    let mut q = VecDeque::from([main_ingredient]);
    while let Some(item) = q.pop_front() {
        if seen.insert(item) {
            if let Some(ingrs) = ingredients.get(item) {
                for ingr in ingrs { 
                    q.push_back(ingr);
                }
            }  
        }
    }
    seen
    }


#[allow(unused_variables)]
pub fn part_three(notes: &str) -> Option<String> {
    let mut rev_ingredients: HashMap<&str, Vec<&str>> = HashMap::new();
    for line in notes.lines() {
        let (key, ingr) = line.split_once(':').unwrap();
        for ing in ingr.split(',') {
            rev_ingredients.entry(ing).or_default().push(key);
        }
    }
    let count = ["NULLv1", "NULLv2", "NULLv3"]
        .into_iter()
        .flat_map(|version| uses(&rev_ingredients, version))
        .counts()
        .into_iter()
        .filter(|&(item, n)| n > 1 && !item.starts_with("NULL"))
        .count();

    Some(count.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ec::read_example_file;

    #[test]
    fn test_part_one() {
        let result = part_one(&read_example_file(6, 1));
        assert_eq!(result, Some(7.to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&read_example_file(6, 2));
        assert_eq!(result, Some(6.to_string()));
    }

    #[test]
    fn test_part_three() {
        let result = part_three(&read_example_file(6, 3));
        assert_eq!(result, Some(3.to_string()));
    }
}
