
fn part1() -> i64 {
    let ranges = include_str!("input_ranges.txt");
    let mut ret = 0;
    let ranges_vec: Vec<(i64, i64)> = ranges.lines().map(|line| {
        let mut parts = line.split('-');
        let start: i64 = parts.next().unwrap().parse().unwrap();
        let end: i64 = parts.next().unwrap().parse().unwrap();
        (start, end)
    }).collect();
    println!("{:?}", ranges_vec);
    let ids = include_str!("input_ids.txt");
    let ids_vec: Vec<i64> = ids.lines().map(|line| line.parse().unwrap()).collect();

    // println!("{:?}", ids_vec);
    for id in ids_vec {
        // println!("Checking id {}", id);
        for (start, end) in ranges_vec.iter() {
            if id >= *start && id <= *end {
                // println!("Found id {} in range {}-{}", id, start, end);
                ret += 1;
                break;
            }
        }
    }





    ret
}

fn get_disjoint_ranges(ranges_vec: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    // get disjoint ranges
    let mut new_ranges: Vec<(i64, i64)> = Vec::new();

    for i in 0..ranges_vec.len() {
        let start1 = ranges_vec[i].0;
        let end1 = ranges_vec[i].1;
        for j in i+1..ranges_vec.len() {
            let start2 = ranges_vec[j].0;
            let end2 = ranges_vec[j].1;
            if start1 >= end2 || end1 <= start2 {
                new_ranges.push((start1, end1));
                break;
            }
        }
    }

    new_ranges
}


fn get_overlap(start1: i64, end1: i64, start2: i64, end2: i64) -> i64 {
    if start1 > end2 || end1 < start2 {
        return 0;
    }
    let overlap;
    if start1 <= start2 {
        if end1 >= end2 {
            overlap = end2 - start2 + 1;
        }
        else {
            overlap = end1 - start2 + 1;
        }
    }
    else {
        if end1 >= end2 {
            overlap = end2 - start1 + 1;
        }
        else {
            overlap = end1 - start1 + 1;
        }
    }
    overlap
}
fn part2() -> i64 {
    let ranges = include_str!("input_ranges.txt");
    let mut ret = 0;
    let mut ranges_vec: Vec<(i64, i64)> = ranges.lines().map(|line| {
        let mut parts = line.split('-');
        let start: i64 = parts.next().unwrap().parse().unwrap();
        let end: i64 = parts.next().unwrap().parse().unwrap();
        (start, end)
    }).collect();

    // let new_ranges = get_disjoint_ranges(ranges_vec);

    // make ranges disjoint

    // sort ranges by start
    ranges_vec.sort_by(|a, b| a.0.cmp(&b.0));

    ret += (ranges_vec[0].1 - ranges_vec[0].0 + 1);
    let mut current_end = ranges_vec[0].1;
    for i in 1..ranges_vec.len() {
        let start = ranges_vec[i].0;
        let end = ranges_vec[i].1;

        if start <= current_end {
            if end > current_end {
                ret += (end - current_end);
                current_end = end;
            }
        }
        else {
            ret += (end - start + 1);
            current_end = end;
        }

    }


    // for i in 0..ranges_vec.len() {
    //     let start1 = ranges_vec[i].0;
    //     let end1 = ranges_vec[i].1;
    //     ret += (end1 - start1 + 1);
    //
    //     for j in i+1..ranges_vec.len() {
    //         let start2 = ranges_vec[j].0;
    //         let end2 = ranges_vec[j].1;
    //         let overlap = get_overlap(start1, end1, start2, end2);
    //         ret -= overlap;
    //     }
    // }
    // for range in new_ranges.iter() {
    //     ret += (range.1 - range.0 + 1);
    //
    // }
    // let mut new_ranges: Vec<(i64, i64)> = ranges_vec.clone();
    // for i in 0..1000 {
    //     new_ranges = get_ranges(new_ranges);
    // }
    //
    // println!("{:?}", new_ranges);
    // for range in new_ranges.iter() {
    //     ret += (range.1 - range.0 + 1)
    // }

    ret
}


fn main() {
    let res = part2();
    println!("Result: {}", res);

}
