#[track_caller]
fn check(normal: Vector, light: Vector, expected: f64) {
    let what = format!("brightness({normal:?}, {light:?})");
    check_close(&what, brightness(normal, light), expected);
}

fn test_a_ball_in_the_light() {
    let size = 41;
    for frame in 0..18 {
        let angle = 2.0 * std::f64::consts::PI * frame as f64 / 18.0;
        let (lx, lz) = rotate(0.0, -0.8, angle);
        let mut canvas = new_canvas(size, size);
        for row in 0..size {
            for column in 0..size {
                let (x, y) = ((column as f64 - 20.0) / 40.0, (row as f64 - 20.0) / 40.0);
                let length = (x * x + y * y + 1.0).sqrt();
                let ray = (x / length, y / length, 1.0 / length);
                if let Some(distance) = hit_ball(ray, (0.0, 0.0, 5.0), 2.0) {
                    let part = distance / 2.0;
                    let normal = (ray.0 * part, ray.1 * part, ray.2 * part - 2.5);
                    let shade = 1.0 + 8.0 * brightness(normal, (lx, -0.6, lz));
                    canvas[row][column] = (b'0' + shade.round().min(9.0) as u8) as char;
                }
            }
        }
        show_picture("The lamp moves around the ball", &rows_of(&canvas));
    }
    check((0.0, 0.0, -1.0), (0.0, 0.0, -1.0), 1.0);
}

fn test_from_the_side() {
    check((0.0, 0.0, -1.0), (1.0, 0.0, 0.0), 0.0);
}

fn test_slanted() {
    check((0.0, 0.0, -1.0), (0.6, 0.0, -0.8), 0.8);
    check((0.6, 0.8, 0.0), (0.8, 0.6, 0.0), 0.96);
}

fn test_from_behind() {
    check((0.0, 0.0, -1.0), (0.0, 0.0, 1.0), 0.0);
}

fn main() {
    run_tests![
        test_a_ball_in_the_light,
        test_from_the_side,
        test_slanted,
        test_from_behind,
    ];
}
