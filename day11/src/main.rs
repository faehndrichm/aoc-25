use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
};

fn compress_3char(s: &str) -> u32 {
    let bytes = s.as_bytes();
    assert!(
        bytes.len() == 3,
        "String must be exactly 3 chars, got '{}",
        s
    );
    ((bytes[0] as u32) << 16) | ((bytes[1] as u32) << 8) | (bytes[2] as u32)
}

fn main() {
    let reader = BufReader::new(File::open("day11/input.txt").unwrap());

    let points: HashMap<u32, Vec<u32>> = reader
        .lines()
        .map_while(Result::ok)
        .map(|line| {
            let (key, rest) = line.split_once(':').unwrap();

            let source = compress_3char(key.trim());
            let targets: Vec<u32> = rest
                .trim_start()
                .trim()
                .split(' ')
                .map(|s| compress_3char(s))
                .collect();

            (source, targets)
        })
        .collect();

    let res1 = solve1(&points);
    println!("Result 1: {}", res1);
    let res2 = solve2(&points);
    println!("Result 2: {}", res2);
}

fn solve1(points: &HashMap<u32, Vec<u32>>) -> u32 {
    let start = compress_3char("you");
    let target = compress_3char("out");

    let mut total = 0;

    let queue: &mut Vec<u32> = &mut Vec::new();

    queue.push(start);

    while let Some(node) = queue.pop() {
        for &neighbor in points.get(&node).unwrap_or(&Vec::new()).iter() {
            if neighbor == target {
                total += 1;
            } else {
                queue.push(neighbor);
            }
        }
    }

    total
}

fn solve2(points: &HashMap<u32, Vec<u32>>) -> u64 {
    let start = compress_3char("svr");
    let target = compress_3char("out");

    let dac = compress_3char("dac");
    let fft = compress_3char("fft");

    let mut dp: HashMap<(u32, bool, bool), u64> = HashMap::new();

    let total = count_paths_rec(start, target, dac, fft, false, false, points, &mut dp);

    // let queue: &mut Vec<(u32, bool, bool)> = &mut Vec::new();

    // queue.push((start, false, false));

    // while let Some((node, dac_seen, fft_seen)) = queue.pop() {
    //     for &neighbor in points.get(&node).unwrap_or(&Vec::new()).iter() {
    //         if neighbor == target && dac_seen && fft_seen {
    //             if total % 1_000_000 == 0 {
    //                 println!("Found path: {:?}", total);
    //             }
    //             total += 1;
    //         } else {
    //             let dac_seen = dac_seen || neighbor == dac;
    //             let fft_seen = fft_seen || neighbor == fft;
    //             queue.push((neighbor, dac_seen, fft_seen));
    //         }
    //     }
    // }

    total
}

fn count_paths_rec(
    node: u32,
    target: u32,
    dac: u32,
    fft: u32,
    dac_seen: bool,
    fft_seen: bool,
    points: &HashMap<u32, Vec<u32>>,
    dp: &mut HashMap<(u32, bool, bool), u64>,
) -> u64 {
    if node == target && dac_seen && fft_seen {
        return 1;
    } else if node == target {
        return 0;
    }

    let mut count = 0;
    for &neighbor in points.get(&node).unwrap_or(&Vec::new()).iter() {
        let dac_seen = dac_seen || neighbor == dac;
        let fft_seen = fft_seen || neighbor == fft;

        let cur_count = if let Some(&val) = dp.get(&(neighbor, dac_seen, fft_seen)) {
            val
        } else {
            let val = count_paths_rec(neighbor, target, dac, fft, dac_seen, fft_seen, points, dp);
            dp.insert((neighbor, dac_seen, fft_seen), val);
            val
        };

        count += cur_count;
    }

    count
}
