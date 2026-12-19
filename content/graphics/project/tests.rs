use std::f64::consts::PI;

#[track_caller]
fn check(x: f64, y: f64, z: f64, zoom: f64, expected: (f64, f64)) {
    let result = project(x, y, z, zoom);
    check_close(
        &format!("the x of project({x}, {y}, {z}, {zoom})"),
        result.0,
        expected.0,
    );
    check_close(
        &format!("the y of project({x}, {y}, {z}, {zoom})"),
        result.1,
        expected.1,
    );
}

fn test_a_cube() {
    // The bits of the number say on which side a corner is.
    let side = |corner: usize, bit: usize| if corner >> bit & 1 == 1 { 1.0 } else { -1.0 };
    for frame in 0..36 {
        let mut canvas = new_canvas(49, 49);
        let place = |corner: usize| {
            let (x, z) = rotate(side(corner, 0), side(corner, 2), PI * frame as f64 / 18.0);
            let (y, z) = rotate(side(corner, 1), z, 0.5);
            let (x, y) = project(x, y, z + 4.0, 48.0);
            ((24.0 + x).round() as i32, (24.0 + y).round() as i32)
        };
        for corner in 0..8 {
            for other in [corner | 1, corner | 2, corner | 4] {
                let ((x0, y0), (x1, y1)) = (place(corner), place(other));
                draw_line(&mut canvas, x0, y0, x1, y1, 'c');
            }
        }
        show_picture("A cube in space", &rows_of(&canvas));
    }
    check(0.0, 0.0, 4.0, 48.0, (0.0, 0.0));
}

fn test_twice_as_far() {
    check(1.0, 2.0, 2.0, 10.0, (5.0, 10.0));
    check(1.0, 2.0, 4.0, 10.0, (2.5, 5.0));
}

fn test_to_the_left() {
    check(-3.0, 1.0, 1.0, 7.0, (-21.0, 7.0));
}

fn main() {
    run_tests![test_a_cube, test_twice_as_far, test_to_the_left];
}
