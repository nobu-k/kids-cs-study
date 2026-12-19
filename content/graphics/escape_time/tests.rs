fn test_the_picture() {
    for zoom in [1.0, 4.0, 16.0, 64.0] {
        let mut canvas = new_canvas(72, 48);
        let (left, top) = if zoom == 1.0 {
            (-0.4935, 0.0)
        } else {
            (-0.7435, 0.1314)
        };
        for row in 0..48 {
            for column in 0..72 {
                let x = left + (column as f64 - 36.0) / 24.0 / zoom;
                let y = top + (row as f64 - 24.0) / 24.0 / zoom;
                let time = escape_time(x, y, 80);
                canvas[row][column] = if time == 80 {
                    '0'
                } else if zoom == 1.0 {
                    b"234567899"[(time / 4).min(8)] as char
                } else {
                    b"bcgyormp"[time / 3 % 8] as char
                };
            }
        }
        show_picture(&format!("Enlarged {zoom} times"), &rows_of(&canvas));
    }
    check_equal("escape_time(0.0, 0.0, 80)", escape_time(0.0, 0.0, 80), 80);
}

#[track_caller]
fn check(x: f64, y: f64, expected: usize) {
    let what = format!("escape_time({x:?}, {y:?}, 50)");
    check_equal(&what, escape_time(x, y, 50), expected);
}

fn test_points_that_escape() {
    check(2.0, 1.0, 1);
    check(1.0, 0.0, 3);
    check(0.5, 0.0, 5);
}

fn test_points_that_stay() {
    check(-1.0, 0.0, 50);
    check(0.0, 1.0, 50);
}

fn main() {
    run_tests![
        test_the_picture,
        test_points_that_escape,
        test_points_that_stay,
    ];
}
