#![allow(dead_code)]

use std::cmp;

// convert symbols to numbers in matrix
fn get_matrix(forest: &str) -> Vec<Vec<usize>> {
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
    matrix
}

// check if top left coord can form a square with length and rotation
fn is_rotated_sqr(
    matrix: &Vec<Vec<usize>>,
    x: usize,
    y: usize,
    len: usize,
    rotation: usize,
) -> bool {
    // log::info!(
    //     "x{x},y{y},len{len},rotation{rotation},matrix{}",
    //     matrix.len()
    // );

    // TODO handle out of bound better
    if x < rotation
        || x + len > matrix.len() - 1
        || y + len > matrix.len() - 1
        || y + rotation > matrix.len() - 1
        || y + rotation + len > matrix.len() - 1
    {
        return false;
    }

    let top_left = (x, y);
    let top_right = (x + len, y + rotation);
    let bot_left = (x - rotation, y + len);
    let bot_right = (x + len - rotation, y + len + rotation);

    if matrix[top_left.1][top_left.0] == 1
        && matrix[top_right.1][top_right.0] == 1
        && matrix[bot_left.1][bot_left.0] == 1
        && matrix[bot_right.1][bot_right.0] == 1
    {
        true
    } else {
        false
    }
}

fn count_squares_base(forest: &str, allow_rotation: bool) -> usize {
    let matrix: Vec<Vec<usize>> = get_matrix(forest);

    let mut total = 0;
    for (y, row) in matrix.iter().enumerate() {
        if y == matrix.len() {
            break;
        }

        for x in 0..row.len() - 1 {
            let max_len = cmp::min(row.len() - x, matrix.len() - y);
            let max_rotation = if allow_rotation { row.len() - 1 } else { 0 };

            for len in 1..=max_len {
                for rotation in 0..=max_rotation {
                    if is_rotated_sqr(&matrix, x, y, len, rotation) {
                        total += 1;
                    }
                }
            }
        }
    }
    total
}

fn count_squares(forest: &str) -> usize {
    count_squares_base(forest, false)
}

fn count_rotated_squares(forest: &str) -> usize {
    count_squares_base(forest, true)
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
        let input = std::fs::read_to_string("src/day3/input-1").unwrap();
        let forests: Vec<&str> = input.split("\n\n").collect();

        assert_eq!(count_rotated_squares(&forests[10]), 1);
        assert_eq!(count_rotated_squares(&forests[11]), 1);
        assert_eq!(count_rotated_squares(&forests[12]), 1);
        assert_eq!(count_rotated_squares(&forests[13]), 1);

        assert_eq!(count_rotated_squares(&forests[14]), 6);
        assert_eq!(count_rotated_squares(&forests[15]), 6);
        assert_eq!(count_rotated_squares(&forests[16]), 5);
        assert_eq!(count_rotated_squares(&forests[17]), 196);

        let input = std::fs::read_to_string("src/day3/input-2").unwrap();
        assert_eq!(count_rotated_squares(&input), 2433);
    }
}
