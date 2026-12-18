type Found = HashMap<Position, Option<Position>>;

/// Counts the steps from `cell` back to the start.
#[track_caller]
fn steps_back(previous: &Found, mut cell: Position) -> usize {
    let mut steps = 0;
    while let Some(next) = previous[&cell] {
        let distance = cell.0.abs_diff(next.0) + cell.1.abs_diff(next.1);
        let what = format!("the number of steps from {next:?} to {cell:?}");
        check_equal(&what, distance, 1);
        cell = next;
        steps += 1;
        if steps > previous.len() {
            panic!("the way back never arrives at the start");
        }
    }
    steps
}

fn test_the_start_has_no_previous_cell() {
    let expected = HashMap::from([((0, 0), None)]);
    check_equal(
        "explore(&maze, (0, 0))",
        explore(&maze_of("S#"), (0, 0)),
        expected,
    );
}

fn test_a_corridor() {
    let expected = HashMap::from([
        ((0, 0), None), //
        ((0, 1), Some((0, 0))),
        ((0, 2), Some((0, 1))),
    ]);
    check_equal(
        "explore(&maze, (0, 0))",
        explore(&maze_of("S G"), (0, 0)),
        expected,
    );
}

fn test_the_sample() {
    let previous = explore(&maze_of(SAMPLE), (1, 1));
    check_equal("the number of cells found", previous.len(), 13);
    check_equal("the cell before the goal", previous[&(4, 5)], Some((3, 5)));
    check_equal(
        "the number of steps to the goal",
        steps_back(&previous, (4, 5)),
        7,
    );
}

fn test_the_ways_are_as_short_as_possible() {
    // In an open room, the shortest way to a cell can be calculated.
    let previous = explore(&maze_of(&["      "; 5].join("\n")), (1, 2));
    for row in 0..5usize {
        for column in 0..6usize {
            let steps = steps_back(&previous, (row, column));
            let what = format!("the number of steps to {:?}", (row, column));
            check_equal(&what, steps, row.abs_diff(1) + column.abs_diff(2));
        }
    }
}

fn test_a_part_that_cannot_be_reached() {
    let found = explore(&maze_of("S #G"), (0, 0));
    let mut cells: Vec<Position> = found.into_keys().collect();
    cells.sort();
    check_equal(
        "the cells found (sorted by the test)",
        cells,
        vec![(0, 0), (0, 1)],
    );
}

fn main() {
    run_tests![
        test_the_start_has_no_previous_cell,
        test_a_corridor,
        test_the_sample,
        test_the_ways_are_as_short_as_possible,
        test_a_part_that_cannot_be_reached,
    ];
}
