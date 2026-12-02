#![allow(dead_code)]
use std::collections::HashMap;

fn multiply_common_ids(input: &str) {
    let mut items: HashMap<u16, u16> = HashMap::new();
    for item in input.split('\n') {
        let item: u16 = item.parse().unwrap();
        let occurrences = items.entry(item).or_insert(0);
        *occurrences += 1;
    }
    let mut sorted: Vec<(&u16, &u16)> = items.iter().collect();
    sorted.sort_by_key(|a| a.1);
    let mut most_common: u128 = 1;
    let mut least_common: u128 = 1;
    for (item, _occ) in sorted.iter().rev().take(3) {
        most_common *= u128::from(**item);
    }
    for (item, _occ) in sorted.iter().take(3) {
        least_common *= u128::from(**item);
    }
    log::info!("most common-{} least common-{}", most_common, least_common);
}

#[cfg(test)]
mod test {
    use crate::utils::test_utils::init;

    use super::*;
    #[test]
    fn test_day1() {
        init();
        let input = std::fs::read_to_string("src/day1/input-1").unwrap();
        multiply_common_ids(&input);

        let input = std::fs::read_to_string("src/day1/input-2").unwrap();
        multiply_common_ids(&input);
    }
}
