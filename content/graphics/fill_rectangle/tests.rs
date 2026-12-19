fn test_a_house() {
    let mut canvas = new_canvas(32, 22);
    for step in 0..8 {
        fill_rectangle(&mut canvas, 15 - 2 * step, 2 + step, 2 + 4 * step, 1, 'r');
    }
    fill_rectangle(&mut canvas, 3, 10, 26, 10, 'y');
    fill_rectangle(&mut canvas, 13, 13, 5, 7, 'o');
    for left in [6, 21] {
        fill_rectangle(&mut canvas, left, 12, 4, 4, 'c');
    }
    fill_rectangle(&mut canvas, 0, 20, 32, 2, 'g');
    let rows = rows_of(&canvas);
    show_picture("A house made of rectangles", &rows);
    let expected = "...yyyccccyyyoooooyyyccccyyyy...";
    check_equal("a row of the house", rows[13].as_str(), expected);
}

fn test_the_example() {
    let mut canvas = new_canvas(5, 4);
    fill_rectangle(&mut canvas, 1, 1, 3, 2, 'r');
    let expected = vec![".....", ".rrr.", ".rrr.", "....."];
    let what = "fill_rectangle(&mut canvas, 1, 1, 3, 2, 'r')";
    check_equal(
        what,
        rows_of(&canvas),
        expected.iter().map(ToString::to_string).collect(),
    );
}

fn test_a_single_cell() {
    let mut canvas = new_canvas(3, 2);
    fill_rectangle(&mut canvas, 2, 1, 1, 1, 'b');
    let expected = vec!["...".to_owned(), "..b".to_owned()];
    check_equal(
        "fill_rectangle(&mut canvas, 2, 1, 1, 1, 'b')",
        rows_of(&canvas),
        expected,
    );
}

fn main() {
    run_tests![test_a_house, test_the_example, test_a_single_cell];
}
