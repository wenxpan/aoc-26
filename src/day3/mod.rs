#![allow(dead_code)]

use std::cmp;

// check if top left coord can form a square with length
fn is_sqr(matrix: &Vec<Vec<usize>>, x: usize, y: usize, len: usize) -> bool {
    let top_left = (x, y);
    let top_right = (x + len, y);
    let bot_left = (x, y + len);
    let bot_right = (x + len, y + len);

    if matrix[top_left.0][top_left.1] == 1
        && matrix[top_right.0][top_right.1] == 1
        && matrix[bot_left.0][bot_left.1] == 1
        && matrix[bot_right.0][bot_right.1] == 1
    {
        true
    } else {
        false
    }
}

fn count_squares(forest: &str) -> usize {
    // convert symbols to numbers in matrix
    let mut matrix: Vec<Vec<usize>> = vec![];
    for row in forest.lines() {
        let mut matrix_row: Vec<usize> = vec![];
        for item in row.chars() {
            let number = if item.to_string() == "#" { 1 } else { 0 };
            matrix_row.push(number);
        }
        matrix.push(matrix_row);
    }
    // log::info!("matrix: {:?}", matrix);

    let mut total = 0;
    for (y, row) in matrix.iter().enumerate() {
        if y == matrix.len() {
            break;
        }

        for x in 0..row.len() - 1 {
            let max_len = cmp::min(row.len() - x, matrix.len() - y);

            for len in 1..max_len {
                if is_sqr(&matrix, x, y, len) {
                    total += 1;
                }
            }
        }
    }
    total
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::utils::test_utils::init;

    #[test]
    fn test_day3_1() {
        init();
        let input = std::fs::read_to_string("src/day3/input-1").unwrap();
        let forests: Vec<&str> = input.split("\n\n").collect();
        for forest in &forests[0..4] {
            assert_eq!(count_squares(forest), 1);
        }
        for forest in &forests[4..8] {
            assert_eq!(count_squares(forest), 2);
        }
        assert_eq!(count_squares(&forests[8]), 5);
        assert_eq!(count_squares(&forests[9]), 30);

        let input = std::fs::read_to_string("src/day3/input-2").unwrap();
        assert_eq!(count_squares(&input), 405);
    }

    #[test]
    fn test_day3_2() {
        init();
        let _input = std::fs::read_to_string("src/day3/input-2").unwrap();
    }
}
