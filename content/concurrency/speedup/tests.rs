fn test_a_picture() {
    let (width, height) = (60, 20);
    let mut rows = vec![vec!['.'; width]; height];
    for (color, percent) in [('g', 5.0), ('b', 10.0), ('r', 25.0)] {
        for column in 0..width {
            let value = speedup(percent, 100.0 - percent, 2 * column + 1).round() as usize;
            if value < height {
                rows[height - 1 - value][column] = color;
            }
        }
    }
    let rows: Vec<String> = rows.into_iter().map(String::from_iter).collect();
    show_picture("More workers, but soon there is not much more speed", &rows);
    check_close("speedup(5.0, 95.0, 1)", speedup(5.0, 95.0, 1), 1.0);
}

fn test_the_example() {
    check_close("speedup(2.0, 18.0, 2)", speedup(2.0, 18.0, 2), 20.0 / 11.0);
    check_close("speedup(2.0, 18.0, 18)", speedup(2.0, 18.0, 18), 20.0 / 3.0);
}

fn test_everything_can_be_shared() {
    check_close("speedup(0.0, 10.0, 8)", speedup(0.0, 10.0, 8), 8.0);
}

fn test_nothing_can_be_shared() {
    check_close("speedup(10.0, 0.0, 8)", speedup(10.0, 0.0, 8), 1.0);
}

fn main() {
    run_tests![
        test_a_picture,
        test_the_example,
        test_everything_can_be_shared,
        test_nothing_can_be_shared,
    ];
}
