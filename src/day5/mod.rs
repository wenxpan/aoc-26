#![allow(dead_code)]
use std::collections::HashSet;

#[derive(Debug, Copy, Clone)]
enum MBtn {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
    Unknown,
}

impl MBtn {
    fn press(&self, input: usize) -> usize {
        let output = match &self {
            MBtn::Append(num) => input * 10 + num,
            MBtn::Multiply(num) => input * num,
            MBtn::Divide(num) => input / num,
            MBtn::Replace(num1, num2) => input
                .to_string()
                .replace(&num1.to_string(), &num2.to_string())
                .parse()
                .unwrap(),
            MBtn::Oct => format!("{:o}", input).parse().unwrap(),
            MBtn::Bksp => input / 10,
            _ => input,
        };
        output
    }

    fn allow_zero_input(&self) -> bool {
        match &self {
            MBtn::Append(_) => true,
            _ => false,
        }
    }
}

fn parse_btns(input: &str) -> Vec<MBtn> {
    let mut btns: Vec<MBtn> = vec![];
    let btn_strs: Vec<&str> = input.split(" ").collect();

    // too lazy to parse...
    for btn in btn_strs {
        let btn = match btn {
            "[4]" => MBtn::Append(4),
            "[9]" => MBtn::Append(9),
            "[*7]" => MBtn::Multiply(7),
            "[*9]" => MBtn::Multiply(9),
            "[/2]" => MBtn::Divide(2),
            "[/3]" => MBtn::Divide(3),
            "[1->9]" => MBtn::Replace(1, 9),
            "[0->7]" => MBtn::Replace(0, 7),
            "[oct]" => MBtn::Oct,
            "[bksp]" => MBtn::Bksp,
            _ => MBtn::Unknown,
        };
        btns.push(btn);
    }
    btns
}

fn press_btns(btns: Vec<MBtn>) -> usize {
    let mut output = 0;
    for btn in btns {
        output = btn.press(output);
    }
    output
}

fn get_sum_bfs(input: &str) -> usize {
    let btns = parse_btns(input);
    let mut results: HashSet<usize> = HashSet::new();
    let mut last_results: HashSet<usize> = HashSet::from([0]);
    let mut current_results: HashSet<usize> = HashSet::new();

    for _i in 0..3 {
        // check all possibilities from each of last result
        for input in &last_results {
            for btn in &btns {
                current_results.insert(btn.press(*input));
            }
        }
        // new results become last results and start again
        results.extend(&last_results);
        last_results.clear();
        last_results.extend(&current_results);
        current_results.clear();
    }
    results.extend(&last_results);

    results.iter().sum()
}

fn get_sum_bfs_with_limit(input: &str) -> usize {
    let btns = parse_btns(input);
    let mut results: HashSet<usize> = HashSet::new();
    let mut last_results: HashSet<usize> = HashSet::from([0]);
    let mut current_results: HashSet<usize> = HashSet::new();

    loop {
        // check all possibilities from each of last result
        for input in &last_results {
            for btn in &btns {
                let res = btn.press(*input);
                if res <= 9999 {
                    current_results.insert(res);
                }
            }
        }

        if current_results.len() == last_results.len() {
            break;
        }

        // new results become last results and start again
        results.extend(&last_results);
        last_results.clear();
        last_results.extend(&current_results);
        current_results.clear();
    }
    results.extend(&last_results);

    results.iter().sum()
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::utils::test_utils::init;

    #[test]
    fn test_day5_1() {
        init();

        assert_eq!(press_btns(parse_btns("[9] [oct] [/2]")), 5);
        let input = std::fs::read_to_string("src/day5/input-1").unwrap();
        assert_eq!(get_sum_bfs(&input), 4268);

        let input = std::fs::read_to_string("src/day5/input-2").unwrap();
        assert_eq!(get_sum_bfs(&input), 24359);
    }

    #[test]
    fn test_day5_2() {
        init();
        let input = std::fs::read_to_string("src/day5/input-1").unwrap();
        assert_eq!(get_sum_bfs_with_limit(&input), 35332647);
        let input = std::fs::read_to_string("src/day5/input-2").unwrap();
        assert_eq!(get_sum_bfs_with_limit(&input), 37891524);
    }
}
