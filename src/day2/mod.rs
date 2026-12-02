#![allow(dead_code)]

use std::collections::HashMap;

const PATTERN: &str = "roygbv";

fn distance_of(current_index: usize, target_index: usize, total: &str) -> usize {
    if current_index < target_index {
        target_index - current_index
    } else {
        total.len() - current_index + target_index
    }
}

fn find_total_distance(input: &str) -> usize {
    let mut distance: usize = 0;
    let mut current_index = 0;
    for target in input.chars() {
        let target_index = PATTERN.chars().position(|c| c == target).unwrap();
        distance += distance_of(current_index, target_index, PATTERN);
        current_index = target_index;
    }
    distance
}

fn sort_farthest(self_idx: usize, len: usize) -> Vec<usize> {
    let mut indices: Vec<usize> = (0..len).collect();

    indices.sort_by_key(|&i| {
        let forward_dist = (i as isize - self_idx as isize - 1).rem_euclid(len as isize);
        std::cmp::Reverse(forward_dist)
    });

    indices
}

fn find_best_distance(input: &str) -> usize {
    let mut occurrences: HashMap<usize, usize> = HashMap::new();
    let mut farthest_map: HashMap<usize, Vec<usize>> = HashMap::new();

    for i in 0..6 {
        farthest_map.insert(i, sort_farthest(i, 6));
    }

    for target in input.chars() {
        let target_index = PATTERN.chars().position(|c| c == target).unwrap();
        *occurrences.entry(target_index).or_insert(0) += 1;
    }

    // log::info!("===========occurrences: {occurrences:?}, farthest_map: {farthest_map:?}");

    let mut current_index = 0;
    let mut total_distance = 0;
    let mut rearranged = String::new();
    for _i in 0..input.len() {
        let farthest = farthest_map.get(&current_index).unwrap();
        for next in farthest {
            match occurrences.get(next) {
                Some(0) => {}
                None => {}
                _ => {
                    let target_index = next.to_owned();
                    total_distance += distance_of(current_index, target_index, PATTERN);
                    // log::info!(
                    //     "from {} to {}: {} steps",
                    //     PATTERN.chars().nth(current_index.to_owned()).unwrap(),
                    //     PATTERN.chars().nth(next.to_owned()).unwrap(),
                    //     distance_of(current_index, target_index, PATTERN)
                    // );
                    rearranged.push(PATTERN.chars().nth(next.to_owned()).unwrap());
                    current_index = target_index;
                    *occurrences.entry(target_index).or_insert(0) -= 1;
                    break;
                }
            };
        }
    }

    // log::info!("========input: {input}, rearranged: {rearranged}");
    total_distance
}

#[cfg(test)]
mod test {
    use crate::utils::test_utils::init;

    use super::*;

    #[test]
    fn test_day2_1() {
        init();

        assert_eq!(find_total_distance("roygbv"), 11);
        assert_eq!(find_total_distance("vbgyor"), 30);
        assert_eq!(find_total_distance("vvvvvv"), 35);

        let input = std::fs::read_to_string("src/day2/input-2").unwrap();
        assert_eq!(find_total_distance(&input), 3564);
    }
    #[test]
    fn test_day2_2() {
        init();

        assert_eq!(find_best_distance("rybryb"), 32);
        assert_eq!(find_best_distance("vrvbvg"), 33);
        assert_eq!(find_best_distance("groovyyoyo"), 55);
        assert_eq!(find_best_distance("roygbvroygbvroygbv"), 103);

        let input = std::fs::read_to_string("src/day2/input-2").unwrap();
        assert_eq!(find_best_distance(&input), 5713);
    }
}
