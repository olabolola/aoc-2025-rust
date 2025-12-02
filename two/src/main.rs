use std::env;
use std::fs;

fn is_invalid_id(id: &str) -> bool {
    let str_len = id.len();
    if str_len % 2 != 0 {
        return false;
    }
    let first_half = &id[0..str_len / 2];
    let last_half = &id[str_len / 2..str_len];

    if first_half == last_half {
        return true;
    }
    false
}

fn all_equal(slice: &[String]) -> bool {
    slice.windows(2).all(|w| w[0] == w[1])
}

fn is_invalid_id_2(id: &str) -> bool {
    let str_len = id.len();
    // get factors of str_len
    for i in 1..str_len {
        if str_len % i == 0 {
            // split str into i components
            let components = split_string_evenly(id, i);
            // println!("{:?}", components);
            // check if components are equal
            let allequal = all_equal(&components);
            if allequal {
                // print all elements of components
                for component in components {
                    // println!("{}", component);
                    // println!("i: {}", i);
                }
                return true;
            }
        }
    }
    false
}

fn split_string_evenly(s: &str, n: usize) -> Vec<String> {
    s.chars()
        .collect::<Vec<char>>()
        .chunks(n)
        .map(|chunk| chunk.iter().collect())
        .collect()
}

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

    // let components = split_string_evenly("1212", 2);
    // for component in components {
    //     println!("{}", component);
    // }
    // println!("{}", is_invalid_id_2("1212121212"));
    let string = fs::read_to_string("input/in1.txt").unwrap();
    let mut ret = 0;
    let items: Vec<&str> = string.split(",").collect();
    for item in items {
        let item = item.trim();
        let (first, last) = item.split_once("-").unwrap();
        println!("{}, {}", first, last);
        let first_int = first.parse::<i64>().unwrap();
        let last_int = last.parse::<i64>().unwrap();

        for i in first_int..=last_int {
            let i_str = i.to_string();
            if is_invalid_id_2(&i_str) {
                ret += i;
            }
        }
    }
    println!("ret: {}", ret);
}
