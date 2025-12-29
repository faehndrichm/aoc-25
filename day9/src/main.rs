use std::{
    fs::File,
    io::{BufRead, BufReader},
};

#[derive(Debug, Clone)]
struct Point {
    x: u32,
    y: u32,
}

struct Edge {
    p1: Point,
    p2: Point,
}

fn main() {
    let reader = BufReader::new(File::open("day9/input.txt").unwrap());

    let points: Vec<Point> = reader
        .lines()
        .map_while(Result::ok)
        .map(|line| {
            let coords: Vec<u32> = line.split(',').map(|s| s.parse::<u32>().unwrap()).collect();
            Point {
                x: coords[0],
                y: coords[1],
            }
        })
        .collect();

    let time1 = std::time::Instant::now();

    let res1 = solve1(&points);
    println!("Result 1: {} - took {:?}", res1, time1.elapsed());

    let time2 = std::time::Instant::now();
    let res2 = solve2(&points);
    println!("Result 2: {} - took {:?}", res2, time2.elapsed());
}

fn solve1(points: &Vec<Point>) -> u64 {
    points
        .iter()
        .enumerate()
        .flat_map(|(pi, p)| points.iter().skip(pi + 1).map(move |q| get_area(p, q)))
        .max()
        .unwrap()
}

fn solve2(points: &Vec<Point>) -> u64 {
    let mut max_area = 0;

    let edges: Vec<Edge> = (0..points.len())
        .map(|i| Edge {
            p1: points[i].clone(),
            p2: points[(i + 1) % points.len()].clone(),
        })
        .collect();

    for (pi, p) in points.iter().enumerate() {
        for q in points.iter().skip(pi + 1) {
            let corners = vec![
                Point { x: p.x, y: p.y },
                Point { x: p.x, y: q.y },
                Point { x: q.x, y: q.y },
                Point { x: q.x, y: p.y },
            ];

            let all_inside = corners
                .iter()
                .all(|corner| point_inside_polygon(corner, &edges));

            if !all_inside {
                continue;
            }

            let edges_cross_border = edges_cross_border(&corners, &edges);

            if edges_cross_border {
                continue;
            }

            let area = get_area(p, q);
            if area > max_area {
                max_area = area;
            }
        }
    }

    max_area
}

fn point_inside_polygon(point: &Point, edges: &Vec<Edge>) -> bool {
    let mut inside = false;

    for edge in edges.iter() {
        // check if point is on a vertical edge/border
        if edge.p1.x == edge.p2.x
            && point.x == edge.p1.x
            && point.y >= edge.p1.y.min(edge.p2.y)
            && point.y <= edge.p1.y.max(edge.p2.y)
        {
            return true;
        }

        // check if point is on a horizontal edge/border
        if edge.p1.y == edge.p2.y
            && point.y == edge.p1.y
            && point.x >= edge.p1.x.min(edge.p2.x)
            && point.x <= edge.p1.x.max(edge.p2.x)
        {
            return true;
        }

        // skip horizontal edges
        if edge.p1.y == edge.p2.y {
            continue;
        }

        if ((edge.p1.y > point.y) != (edge.p2.y > point.y)) && edge.p1.x > point.x {
            inside = !inside;
        }
    }

    inside
}

fn edges_cross_border(corners: &Vec<Point>, edges: &Vec<Edge>) -> bool {
    for edge in edges.iter() {
        for i in 0..corners.len() {
            let p1 = &corners[i];
            let p2 = &corners[(i + 1) % corners.len()];

            // check if edge and rectangle edge intersect
            if edges_intersect(p1, p2, &edge.p1, &edge.p2) {
                return true;
            }
        }
    }
    false
}

fn edges_intersect(p1: &Point, p2: &Point, q1: &Point, q2: &Point) -> bool {
    let p_vertical = p1.x == p2.x;
    let q_vertical = q1.x == q2.x;

    match (p_vertical, q_vertical) {
        // Both vertical → cannot cross (only overlap)
        (true, true) => false,
        // Both horizontal → cannot cross (only overlap)
        (false, false) => false,
        // Vertical vs horizontal
        (true, false) => {
            let (vx, vy_min, vy_max) = (p1.x, p1.y.min(p2.y), p1.y.max(p2.y));
            let (hx_min, hx_max, hy) = (q1.x.min(q2.x), q1.x.max(q2.x), q1.y);
            vx > hx_min && vx < hx_max && hy > vy_min && hy < vy_max
        }
        // Horizontal vs vertical → swap arguments
        (false, true) => edges_intersect(q1, q2, p1, p2),
    }
}

fn get_area(p: &Point, q: &Point) -> u64 {
    let length = (p.x as i64 - q.x as i64).abs() as u64 + 1;
    let width = (p.y as i64 - q.y as i64).abs() as u64 + 1;
    length * width
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_area_50() {
        let result = get_area(&Point { x: 2, y: 5 }, &Point { x: 11, y: 1 });
        assert_eq!(result, 50);
    }
}
