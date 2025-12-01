use std::env;
use std::fs;

fn main() {
    let exe_path = env::current_exe().unwrap();
    println!("exe: {:?}", exe_path);

    // Get the src directory relative to the executable
    let src_dir = exe_path
        .parent()
        .unwrap() // target/debug
        .parent()
        .unwrap() // target
        .parent()
        .unwrap() // one (project root)
        .join("src");

    println!("src_dir: {:?}", src_dir);

    env::set_current_dir(&src_dir).unwrap();

    let lines: Vec<String> = fs::read_to_string("input/in1.txt")
        .unwrap()
        .lines()
        .map(String::from)
        .collect();

    let mut cur: i32 = 50;
    let mut ret: i32 = 0;
    let mut prev_val: i32 = 50;
    for s in &lines {
        let first_char = s.chars().next().unwrap();
        // get all chars except the first
        let last_chars = s.chars().skip(1).collect::<String>();
        let num = last_chars.parse::<i32>().unwrap();
        // if first_char is 'R'
        if first_char == 'R' {
            for i in 1..=num {
                cur = (cur + 1) % 100;
                if cur == 0 {
                    ret += 1;
                }
            }
        }
        if first_char == 'L' {
            for i in 1..=num {
                cur = (cur - 1) % 100;
                if cur == 0 {
                    ret += 1;
                }
            }
        }
    }
    println!("{}", ret);
}
