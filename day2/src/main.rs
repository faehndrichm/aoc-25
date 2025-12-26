fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();

    let id_ranges: Vec<(u64, u64)> = input
        .split(',')
        .map(|chunk| {
            let mut parts = chunk.split('-');
            let start: u64 = parts.next().unwrap().parse().unwrap();
            let end: u64 = parts.next().unwrap().parse().unwrap();
            (start, end)
        })
        .collect();

    let invalid_ids_count = solve1(&id_ranges);
    println!("{}", invalid_ids_count);

    let invalid_ids_count_2 = solve2(&id_ranges);
    println!("{}", invalid_ids_count_2);
}

fn solve1(ranges: &Vec<(u64, u64)>) -> u64 {
    let mut invalid_id_sum = 0;

    for &(start, end) in ranges.iter() {
        for id in start..=end {
            let id_str = id.to_string();
            if !is_valid_id(&id_str) {
                invalid_id_sum += id;
            }
        }
    }

    invalid_id_sum
}

fn is_valid_id(id: &str) -> bool {
    if id.len() % 2 != 0 {
        return true;
    }

    let mid = id.len() / 2;

    let (left, right) = id.split_at(mid);

    left != right
}

fn solve2(ranges: &Vec<(u64, u64)>) -> u64 {
    let mut invalid_id_sum = 0;

    for &(start, end) in ranges.iter() {
        for id in start..=end {
            let id_str = id.to_string();
            if !is_valid_id_2(&id_str) {
                invalid_id_sum += id;
            }
        }
    }

    invalid_id_sum
}

fn is_valid_id_2(id: &str) -> bool {
    let mid = id.len() / 2;

    for i in 1..=mid {
        if id.len() % i != 0 {
            continue;
        }
        let chunks: Vec<String> = id
            .chars()
            .collect::<Vec<char>>()
            .chunks(i)
            .map(|chunk| chunk.iter().collect::<String>())
            .collect();

        let all_same = chunks
            .first()
            .map_or(true, |first| chunks.iter().all(|item| item == first));

        if all_same {
            return false;
        }
    }

    true
}
