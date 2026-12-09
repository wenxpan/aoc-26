#![allow(dead_code)]

use std::collections::HashSet;

const UNKNOWN: char = '?';

fn length_match(barcode: &str, len: usize) -> bool {
    let mut instructions = vec![UNKNOWN; len];
    for chunk in barcode
        .chars()
        .collect::<Vec<char>>()
        .chunks(instructions.len())
    {
        // go through each section and compare
        for (index, value) in chunk.iter().enumerate() {
            let instruction = &instructions[index];
            if value == instruction || value == &UNKNOWN {
                continue;
            }
            // if unknown -> explicit, replace
            if instruction == &UNKNOWN {
                instructions[index] = *value;
                continue;
            }
            // if explicit -> explicit, conflict
            return false;
        }
    }
    true
}

fn count_instruction(barcode: &str) -> usize {
    let unique_chars = barcode
        .chars()
        .filter(|&x| x != UNKNOWN)
        .collect::<HashSet<char>>()
        .len();
    if unique_chars <= 1 {
        return 1;
    }

    for len in unique_chars..barcode.len() {
        if length_match(barcode, len) {
            return len;
        }
    }

    barcode.len()
}

fn count_instructions(input: &str) -> usize {
    let mut total = 0;
    for barcode in input.split("\n").into_iter() {
        total += count_instruction(barcode);
    }
    total
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::utils::test_utils::init;

    #[test]
    fn test_day4_1() {
        init();
        assert_eq!(count_instructions("rgbrgbrgbr"), 3);
        assert_eq!(count_instructions("?rv"), 2);
        assert_eq!(count_instructions("o??v???y"), 5);
        let input = std::fs::read_to_string("src/day4/input-1").unwrap();
        assert_eq!(count_instructions(&input), 16);
        let input = std::fs::read_to_string("src/day4/input-2").unwrap();
        assert_eq!(count_instructions(&input), 8139);
    }

    #[test]
    fn test_day4_2() {
        init();
        let input = std::fs::read_to_string("src/day4/input-3").unwrap();
        assert_eq!(count_instructions(&input.replace(['\r', '\n'], "")), 16);

        let input = std::fs::read_to_string("src/day4/input-2").unwrap();
        assert_eq!(count_instructions(&input.replace(['\r', '\n'], "")), 0);
    }
}
