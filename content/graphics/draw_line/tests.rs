#[track_caller]
fn check(x0: i32, y0: i32, x1: i32, y1: i32, expected: &[&str]) {
    let mut canvas = new_canvas(expected[0].len(), expected.len());
    draw_line(&mut canvas, x0, y0, x1, y1, 'b');
    let what = format!("draw_line(&mut canvas, {x0}, {y0}, {x1}, {y1}, 'b')");
    let expected = expected.iter().map(|row| row.to_string()).collect();
    check_equal(&what, rows_of(&canvas), expected);
}

fn test_many_lines() {
    let mut canvas = new_canvas(48, 48);
    for i in (0..48).step_by(4) {
        draw_line(&mut canvas, 0, i, i, 47, 'b');
        draw_line(&mut canvas, 47, 47 - i, 47 - i, 0, 'o');
    }
    let caption = "Two curves that consist only of straight lines";
    show_picture(caption, &rows_of(&canvas));
    let drawn = canvas.iter().flatten().any(|&cell| cell != '.');
    check_equal("Is something drawn?", drawn, true);
}

fn test_horizontal_and_vertical() {
    check(1, 1, 3, 1, &[".....", ".bbb."]);
    check(2, 0, 2, 2, &["..b", "..b", "..b"]);
}

fn test_diagonal() {
    check(0, 0, 2, 2, &["b..", ".b.", "..b"]);
    check(2, 0, 0, 2, &["..b", ".b.", "b.."]);
}

fn test_flat_and_steep() {
    check(0, 0, 6, 2, &["bb.....", "..bbb..", ".....bb"]);
    check(0, 0, 1, 3, &["b.", "b.", ".b", ".b"]);
}

fn test_a_single_point() {
    check(1, 0, 1, 0, &[".b."]);
}

fn main() {
    run_tests![
        test_many_lines,
        test_horizontal_and_vertical,
        test_diagonal,
        test_flat_and_steep,
        test_a_single_point,
    ];
}
