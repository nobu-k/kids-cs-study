use std::f64::consts::PI;

#[track_caller]
fn check(x: f64, y: f64, angle: f64, expected: (f64, f64)) {
    let result = rotate(x, y, angle);
    check_close(
        &format!("the x of rotate({x}, {y}, {angle:.3})"),
        result.0,
        expected.0,
    );
    check_close(
        &format!("the y of rotate({x}, {y}, {angle:.3})"),
        result.1,
        expected.1,
    );
}

fn test_a_star() {
    for frame in 0..24 {
        let mut canvas = new_canvas(45, 45);
        // Every second corner of a pentagon makes a star.
        let corner = |i: usize| {
            let angle = 4.0 * PI * i as f64 / 5.0 + 2.0 * PI * frame as f64 / 24.0 / 5.0;
            let (x, y) = rotate(0.0, -20.0, angle);
            ((22.0 + x).round() as i32, (22.0 + y).round() as i32)
        };
        for i in 0..5 {
            let ((x0, y0), (x1, y1)) = (corner(i), corner(i + 1));
            draw_line(&mut canvas, x0, y0, x1, y1, 'y');
        }
        show_picture("A turning star", &rows_of(&canvas));
    }
    check(0.0, -20.0, 0.0, (0.0, -20.0));
}

fn test_a_quarter_turn() {
    check(1.0, 0.0, PI / 2.0, (0.0, 1.0));
    check(0.0, 1.0, PI / 2.0, (-1.0, 0.0));
}

fn test_half_a_turn() {
    check(3.0, 2.0, PI, (-3.0, -2.0));
}

fn test_there_and_back() {
    let (x, y) = rotate(3.0, 4.0, 0.7);
    check(x, y, -0.7, (3.0, 4.0));
}

fn main() {
    run_tests![
        test_a_star,
        test_a_quarter_turn,
        test_half_a_turn,
        test_there_and_back,
    ];
}
