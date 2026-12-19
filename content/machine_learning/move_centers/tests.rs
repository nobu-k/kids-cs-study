fn test_three_groups() {
    let places = [(12.0, 12.0), (36.0, 16.0), (22.0, 36.0)];
    let numbers = random_numbers(360, 19, 4);
    let point = |(i, n): (usize, &[usize])| {
        let (cx, cy) = places[i % 3];
        let x = cx + (n[0] + n[1]) as f64 / 2.0 - 9.0;
        (x, cy + (n[2] + n[3]) as f64 / 2.0 - 9.0)
    };
    let points: Vec<Point> = numbers.chunks(4).enumerate().map(point).collect();
    let mut centers = vec![(3.0, 44.0), (8.0, 45.0), (44.0, 40.0)];
    for round in 0..10 {
        let mut rows = vec![vec!['.'; SIZE]; SIZE];
        for &(x, y) in &points {
            let color = ['r', 'g', 'b'][nearest_center(&centers, (x, y))];
            rows[y as usize][x as usize] = color;
        }
        for &(x, y) in &centers {
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let (x, y) = (x as usize + dx, y as usize + dy);
                rows[y.min(SIZE - 1)][x.min(SIZE - 1)] = '#';
            }
        }
        let rows: Vec<String> = rows.into_iter().map(String::from_iter).collect();
        show_picture(&format!("Round {round}"), &rows);
        centers = move_centers(&points, &centers);
    }
    let is_near = |a: Point, b: Point| (a.0 - b.0).powi(2) + (a.1 - b.1).powi(2) <= 9.0;
    let all = places
        .iter()
        .all(|&place| centers.iter().any(|&center| is_near(center, place)));
    check_equal("Does every group have a center near it?", all, true);
}

#[track_caller]
fn check(points: &[Point], centers: &[Point], expected: &[Point]) {
    let what = format!("move_centers(&{points:?}, &{centers:?})");
    check_equal(&what, move_centers(points, centers), expected.to_vec());
}

fn test_one_round() {
    let points = [
        (1.0, 1.0),
        (3.0, 1.0),
        (2.0, 4.0),
        (10.0, 10.0),
        (12.0, 10.0),
    ];
    check(
        &points,
        &[(0.0, 0.0), (9.0, 9.0)],
        &[(2.0, 2.0), (11.0, 10.0)],
    );
}

fn test_a_center_without_points() {
    let points = [(1.0, 1.0), (3.0, 3.0)];
    check(
        &points,
        &[(2.0, 1.0), (50.0, 50.0)],
        &[(2.0, 2.0), (50.0, 50.0)],
    );
}

fn main() {
    run_tests![
        test_three_groups,
        test_one_round,
        test_a_center_without_points
    ];
}
