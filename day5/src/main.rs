fn main() {
    let input = std::fs::read_to_string("day5/input.txt").unwrap();

    let (ingredients_str, id_str) = input.split_once("\n\n").unwrap();

    let id_ranges: Vec<(u64, u64)> = ingredients_str
        .split('\n')
        .map(|chunk| {
            let mut parts = chunk.split('-');
            let start: u64 = parts.next().unwrap().parse().unwrap();
            let end: u64 = parts.next().unwrap().parse().unwrap();
            (start, end)
        })
        .collect();

    let ids = id_str
        .lines()
        .map(|line| line.parse::<u64>().unwrap())
        .collect::<Vec<u64>>();

    let start = std::time::Instant::now();
    let invalid_ids_count = solve1(&id_ranges, &ids);
    println!("{}", invalid_ids_count);
    println!("{:?}", start.elapsed());

    let start2 = std::time::Instant::now();
    let invalid_ids_count_2 = solve2(&id_ranges);
    println!("{}", invalid_ids_count_2);
    println!("{:?}", start2.elapsed());
}

fn solve1(ranges: &Vec<(u64, u64)>, ids: &Vec<u64>) -> usize {
    ids.iter()
        .filter(|&&id| ranges.iter().any(|&(start, end)| start <= id && id <= end))
        .count()
}

fn solve2(ranges: &Vec<(u64, u64)>) -> u64 {
    let mut count = 0;
    let mut sorted_ranges = ranges.to_vec();
    sorted_ranges.sort();

    let mut limit = 0;
    for &(start, end) in sorted_ranges.iter() {
        let lower_bound = start.max(limit + 1);
        let upper_bound = limit.max(end);

        // println!("{lower_bound} to {upper_bound}");

        if upper_bound >= lower_bound {
            count += upper_bound - lower_bound + 1;
            limit = upper_bound;
        }
    }

    count
}
