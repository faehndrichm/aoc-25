use std::{
    fs::File,
    io::{BufRead, BufReader},
};

#[derive(Debug)]
struct Point {
    x: u32,
    y: u32,
    z: u32,
}

fn main() {
    // input
    // 162,817,812
    // 57,618,57
    let reader = BufReader::new(File::open("day8/input.txt").unwrap());

    let points: Vec<Point> = reader
        .lines()
        .map_while(Result::ok)
        .map(|line| {
            let coords: Vec<u32> = line.split(',').map(|s| s.parse::<u32>().unwrap()).collect();
            Point {
                x: coords[0],
                y: coords[1],
                z: coords[2],
            }
        })
        .collect();

    let mut time = std::time::Instant::now();

    let res1 = solve1(&points);
    println!("Result 1: {}", res1);
    println!("Time 1: {:?}", time.elapsed());

    time = std::time::Instant::now();
    let res2 = solve2(&points);
    println!("Result 2: {}", res2);
    println!("Time 2: {:?}", time.elapsed());
}

fn solve1(points: &Vec<Point>) -> u64 {
    let mut distances: Vec<(u64, usize, usize)> = get_distances(points);
    distances.sort();

    let mut graph: Vec<Vec<usize>> = vec![Vec::new(); points.len()];

    for i in 0..distances.len() {
        if i == 10 {
            break;
        }
        let (_, p_idx, q_idx) = distances[i];
        graph[p_idx].push(q_idx);
        graph[q_idx].push(p_idx);
    }

    let mut components = connected_components(&graph);

    components.sort_by_key(|v| std::cmp::Reverse(v.len()));

    (components[0].len() * components[1].len() * components[2].len()) as u64
}

fn solve2(points: &Vec<Point>) -> u64 {
    let mut distances: Vec<(u64, usize, usize)> = get_distances(points);
    distances.sort();

    let mut graph: Vec<Vec<usize>> = vec![Vec::new(); points.len()];

    let mut x_distance = 0;

    for i in 0..distances.len() {
        let (_, p_idx, q_idx) = distances[i];
        graph[p_idx].push(q_idx);
        graph[q_idx].push(p_idx);

        let components = connected_components(&graph);
        if components.len() == 1 {
            println!("found at {}", i);
            x_distance = points[p_idx].x as u64 * points[q_idx].x as u64;
            break;
        }
    }

    x_distance
}

fn get_distances(points: &Vec<Point>) -> Vec<(u64, usize, usize)> {
    points
        .iter()
        .enumerate()
        .flat_map(|(pi, p)| {
            points
                .iter()
                .skip(pi + 1)
                .enumerate()
                .map(move |(qi, q)| (distance(p, q), pi, qi + pi + 1))
        })
        .collect()
}

fn distance(p: &Point, q: &Point) -> u64 {
    let x: i64 = p.x as i64 - q.x as i64;
    let y: i64 = p.y as i64 - q.y as i64;
    let z: i64 = p.z as i64 - q.z as i64;

    let d: u64 = (x * x + y * y + z * z) as u64;

    d.isqrt()
}

fn dfs(u: usize, graph: &Vec<Vec<usize>>, visited: &mut Vec<bool>, component: &mut Vec<usize>) {
    visited[u] = true;
    component.push(u);

    for &v in &graph[u] {
        if !visited[v] {
            dfs(v, graph, visited, component);
        }
    }
}

fn connected_components(graph: &Vec<Vec<usize>>) -> Vec<Vec<usize>> {
    let mut visited = vec![false; graph.len()];
    let mut components = vec![];

    for u in 0..graph.len() {
        if !visited[u] {
            let mut component = vec![];
            dfs(u, graph, &mut visited, &mut component);
            components.push(component);
        }
    }

    components
}
