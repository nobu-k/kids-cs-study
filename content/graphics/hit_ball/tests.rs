#[track_caller]
fn check(direction: Vector, center: Vector, radius: f64, expected: f64) {
    let what = format!("hit_ball({direction:?}, {center:?}, {radius:?})");
    let result = hit_ball(direction, center, radius);
    check_equal(&format!("Does {what} hit?"), result.is_some(), true);
    check_close(&what, result.unwrap(), expected);
}

fn test_two_balls() {
    let balls = [('r', (-1.0, 0.0, 5.0), 1.5), ('b', (1.5, 0.5, 7.0), 2.0)];
    let mut canvas = new_canvas(60, 44);
    for row in 0..44 {
        for column in 0..60 {
            let (x, y) = ((column as f64 - 29.5) / 40.0, (row as f64 - 21.5) / 40.0);
            let length = (x * x + y * y + 1.0).sqrt();
            let ray = (x / length, y / length, 1.0 / length);
            let mut nearest = f64::INFINITY;
            for (color, center, radius) in balls {
                if let Some(distance) = hit_ball(ray, center, radius) {
                    if distance < nearest {
                        nearest = distance;
                        canvas[row][column] = color;
                    }
                }
            }
        }
    }
    show_picture(
        "The red ball is in front of the blue one",
        &rows_of(&canvas),
    );
    check_equal("the cell in the middle", canvas[22][30], 'r');
}

fn test_straight_ahead() {
    check((0.0, 0.0, 1.0), (0.0, 0.0, 10.0), 2.0, 8.0);
}

fn test_touch_the_edge() {
    check((0.0, 0.0, 1.0), (2.0, 0.0, 10.0), 2.0, 10.0);
}

fn test_miss() {
    let result = hit_ball((0.0, 0.0, 1.0), (3.0, 0.0, 10.0), 2.0);
    check_equal(
        "hit_ball((0.0, 0.0, 1.0), (3.0, 0.0, 10.0), 2.0)",
        result,
        None,
    );
}

fn test_a_slanted_ray() {
    check((0.6, 0.0, 0.8), (6.0, 0.0, 8.0), 1.0, 9.0);
}

fn main() {
    run_tests![
        test_two_balls,
        test_straight_ahead,
        test_touch_the_edge,
        test_miss,
        test_a_slanted_ray,
    ];
}
