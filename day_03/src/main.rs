use std::io::Lines;

fn part_1() -> i64 {
    let input = include_str!("input.txt");

    let lines = input.lines();
    let mut cur = 0;

    for line in lines {
        let no_digits = line.len();
        let chars: Vec<char> = line.chars().collect();
        // get max digit except the last one
        let mut max_digit = 0;
        let mut max_index = 0;
        let mut max_digit_2 = 0;
        for (i, c) in chars[..no_digits - 1].iter().enumerate() {
            let digit = c.to_digit(10).unwrap();
            if digit > max_digit {
                max_digit = digit;
                max_index = i;
            }
            // println!("{}", digit);
        }

        for c in &chars[max_index + 1..] {
            let digit = c.to_digit(10).unwrap();
            if digit > max_digit_2 {
                max_digit_2 = digit;
            }
        }

        let combined = format!("{}{}", max_digit, max_digit_2);
        let combined_int = combined.parse::<i64>().unwrap();
        cur += combined_int;
    }

    return cur;
}

fn get_max_digit(start: u64, end: u64, chars: &Vec<char>) -> (i64, u64) {
    let mut max_digit: u64 = 0;
    let mut max_index = 0;

    for (i, c) in chars[start as usize..end as usize].iter().enumerate() {
        let digit: u64 = c.to_digit(10).unwrap() as u64;
        if digit > max_digit {
            max_digit = digit;
            max_index = (start + i as u64);
        }
    }
    return (max_index as i64, max_digit);
}
fn part_2() -> i64 {
    let input = include_str!("input.txt");

    let lines = input.lines();
    let mut cur = 0;

    let no_chars_left = 12;
    for line in lines {
        let mut ret = 0;
        let mut last_collected_index: i64 = -1;
        let no_digits = line.len();
        let chars: Vec<char> = line.chars().collect();

        for i in 0..no_chars_left {
            let max_digit;
            (last_collected_index, max_digit) = get_max_digit((last_collected_index + 1) as u64, (no_digits - no_chars_left + 1 + i) as u64, &chars);
            ret = ret * 10 + max_digit;
            println!("ret {}", ret);
        }
        // println!("ret {}", ret);
        cur += ret;
    }

    cur as i64
}

fn main() {
    // let part1 = part_1();
    let part2 = part_2();
    println!("{}", part2);
}
