#![allow(dead_code)]
use itertools::Itertools;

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

fn get_sum_most_3(input: &str) -> usize {
    let btns = parse_btns(input);
    let combos: Vec<Vec<_>> = (1..=3)
        .flat_map(|len| std::iter::repeat_n(btns.iter().copied(), len).multi_cartesian_product())
        .collect();

    let mut res = vec![];
    for combo in combos {
        let number = press_btns(combo.to_owned());
        if number != 0 {
            res.push(number);
        }
    }
    res.sort();
    res.dedup();

    res.iter().sum()
}

fn press_btns_with_limit(btns: Vec<MBtn>) -> usize {
    let mut output = 0;
    for btn in btns {
        if output == 0 && !btn.allow_zero_input() {
            return 0;
        }
        let number = btn.press(output);
        if number.to_string().len() > 4 {
            return output;
        }
        output = number;
    }
    output
}

fn get_sum_all(input: &str) -> usize {
    let btns = parse_btns(input);
    log::info!("getting combos start");
    let combos: Vec<Vec<_>> = (1..=8)
        .flat_map(|len| std::iter::repeat_n(btns.iter().copied(), len).multi_cartesian_product())
        .collect();

    log::info!("getting combos done, {}", combos.len());

    let mut res = vec![];
    for combo in combos {
        let number = press_btns_with_limit(combo.to_owned());
        if number != 0 {
            res.push(number);
        }
    }
    res.sort();
    res.dedup();

    res.iter().sum()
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
        assert_eq!(get_sum_most_3(&input), 4268);
        let input = std::fs::read_to_string("src/day5/input-2").unwrap();
        assert_eq!(get_sum_most_3(&input), 0);
    }

    #[test]
    fn test_day5_2() {
        init();
        // let input = std::fs::read_to_string("src/day5/input-1").unwrap();
        // assert_eq!(get_sum_all(&input), 35332647);
        let input = std::fs::read_to_string("src/day5/input-2").unwrap();
        assert_eq!(get_sum_all(&input), 0);
    }
}
