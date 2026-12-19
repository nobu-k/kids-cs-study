#[track_caller]
fn check(rows: &[&str], x: usize, y: usize, expected: &[&str]) {
    let mut canvas: Canvas = rows.iter().map(|row| row.chars().collect()).collect();
    fill_area(&mut canvas, x, y, 'o');
    let expected = expected.iter().map(|row| row.to_string()).collect();
    let what = format!("fill_area of {rows:?}, {x}, {y}, 'o'");
    check_equal(&what, rows_of(&canvas), expected);
}

fn test_a_window() {
    let mut canvas = new_canvas(41, 41);
    for (cx, cy) in [(14, 14), (26, 14), (14, 26), (26, 26)] {
        let mut ring = new_canvas(41, 41);
        draw_disk(&mut ring, cx, cy, 13, '0');
        draw_disk(&mut ring, cx, cy, 12, '.');
        for y in 0..41 {
            for x in 0..41 {
                if ring[y][x] == '0' {
                    canvas[y][x] = '0';
                }
            }
        }
    }
    show_picture("Four rings", &rows_of(&canvas));
    for (x, y, color) in [
        (20, 20, 'y'),
        (6, 8, 'r'),
        (34, 8, 'g'),
        (6, 32, 'b'),
        (34, 32, 'p'),
        (20, 6, 'c'),
        (20, 34, 'o'),
    ] {
        fill_area(&mut canvas, x, y, color);
        show_picture("With some color", &rows_of(&canvas));
    }
    check_equal("the cell in the middle", canvas[20][20], 'y');
}

fn test_up_to_a_border() {
    let rows = ["..#..", "..#..", ".#...", "#...."];
    check(&rows, 0, 0, &["oo#..", "oo#..", "o#...", "#...."]);
}

fn test_the_border_itself() {
    let rows = ["..#..", "..#..", ".##.."];
    check(&rows, 2, 0, &["..o..", "..o..", ".oo.."]);
}

fn test_the_same_color() {
    check(&["o.", ".."], 0, 0, &["o.", ".."]);
}

fn main() {
    run_tests![
        test_a_window,
        test_up_to_a_border,
        test_the_border_itself,
        test_the_same_color,
    ];
}
