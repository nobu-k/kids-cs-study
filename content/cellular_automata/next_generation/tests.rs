/// Shows some generations, and returns the last one.
fn film(caption: &str, mut grid: Vec<Vec<u8>>, steps: usize) -> Vec<Vec<u8>> {
    show_picture(caption, &picture_of(&grid));
    for _ in 0..steps {
        grid = next_generation(&grid);
        show_picture(caption, &picture_of(&grid));
    }
    grid
}

fn test_a_glider() {
    let mut rows = vec![".#..........", "..#.........", "###........."];
    rows.extend(["............"; 9]);
    let start = grid_of(&rows);
    let end = film("A glider", start.clone(), 48);
    check_equal(
        "the grid after 48 steps, when the glider has returned",
        end,
        start,
    );
}

fn test_a_pulsar() {
    let half = [
        "....###...###....",
        ".................",
        "..#....#.#....#..",
        "..#....#.#....#..",
        "..#....#.#....#..",
        "....###...###....",
    ];
    let empty = ["................."];
    let mut back = half;
    back.reverse();
    let rows = [&empty[..], &empty, &half, &empty, &back, &empty, &empty].concat();
    let start = grid_of(&rows);
    let end = film("A pulsar", start.clone(), 3);
    check_equal("the grid after 3 steps of a pulsar", end, start);
}

fn test_a_line_turns() {
    let result = next_generation(&grid_of(&[".....", "..#..", "..#..", "..#..", "....."]));
    let expected = grid_of(&[".....", ".....", ".###.", ".....", "....."]);
    check_equal(
        "the next generation of three cells in a column",
        result,
        expected,
    );
}

fn main() {
    run_tests![test_a_glider, test_a_pulsar, test_a_line_turns];
}
