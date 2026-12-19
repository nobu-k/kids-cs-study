#[track_caller]
fn check(width: usize, height: usize, (cx, cy): (i32, i32), radius: i32, expected: &[&str]) {
    let mut canvas = new_canvas(width, height);
    draw_disk(&mut canvas, cx, cy, radius, 'r');
    let what = format!("draw_disk(&mut canvas, {cx}, {cy}, {radius}, 'r')");
    let expected = expected.iter().map(|row| row.to_string()).collect();
    check_equal(&what, rows_of(&canvas), expected);
}

fn test_a_face() {
    let mut canvas = new_canvas(41, 41);
    draw_disk(&mut canvas, 20, 20, 19, 'y');
    draw_disk(&mut canvas, 20, 23, 11, '0');
    draw_disk(&mut canvas, 20, 20, 11, 'y');
    for x in [13, 27] {
        draw_disk(&mut canvas, x, 14, 3, '0');
        draw_disk(&mut canvas, x + 1, 13, 1, '9');
    }
    show_picture("A face made of disks", &rows_of(&canvas));
    check_equal("the cell in the middle", canvas[20][20], 'y');
}

fn test_a_small_disk() {
    let expected = ["..r..", ".rrr.", "rrrrr", ".rrr.", "..r.."];
    check(5, 5, (2, 2), 2, &expected);
    check(3, 3, (1, 1), 0, &["...", ".r.", "..."]);
}

fn test_beyond_the_edge() {
    check(3, 3, (0, 0), 2, &["rrr", "rr.", "r.."]);
    check(2, 2, (-1, 0), 1, &["r.", ".."]);
}

fn main() {
    run_tests![test_a_face, test_a_small_disk, test_beyond_the_edge];
}
