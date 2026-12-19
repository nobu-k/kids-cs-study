#[track_caller]
fn check(cell_count: usize, walls: &[(usize, usize)], expected: &[(usize, usize)]) {
    let what = format!("open_walls({cell_count}, &{walls:?})");
    check_equal(&what, &open_walls(cell_count, walls)[..], expected);
}

fn test_one_wall() {
    check(2, &[(0, 1)], &[(0, 1)]);
}

fn test_four_cells() {
    check(
        4,
        &[(0, 1), (2, 3), (0, 2), (1, 3)],
        &[(0, 1), (2, 3), (0, 2)],
    );
    check(
        4,
        &[(1, 3), (0, 2), (2, 3), (0, 1)],
        &[(1, 3), (0, 2), (2, 3)],
    );
}

fn test_the_example() {
    let walls = [(0, 1), (2, 5), (1, 4), (4, 5), (1, 2), (3, 4), (0, 3)];
    check(6, &walls, &[(0, 1), (2, 5), (1, 4), (4, 5), (3, 4)]);
}

fn test_a_single_cell() {
    check(1, &[], &[]);
}

fn test_a_large_maze() {
    let width = 20;
    let mut walls: Vec<(usize, usize)> = (0..400)
        .filter(|cell| cell % width != width - 1)
        .map(|cell| (cell, cell + 1))
        .collect();
    walls.extend((0..380).map(|cell| (cell, cell + width)));
    walls.sort_by_key(|&(a, b)| (a * 37 + b * 101) % 211);
    let opened = open_walls(400, &walls);
    check_equal(
        "the number of opened walls with 400 cells",
        opened.len(),
        399,
    );
}

fn main() {
    run_tests![
        test_one_wall,
        test_four_cells,
        test_the_example,
        test_a_single_cell,
        test_a_large_maze,
    ];
}
