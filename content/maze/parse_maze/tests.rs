fn test_a_single_row() {
    check_equal(
        "parse_maze(\"S G\")",
        parse_maze("S G"),
        vec![vec!['S', ' ', 'G']],
    );
}

fn test_two_rows() {
    let expected = vec![vec!['#', 'S', '#'], vec!['#', ' ', 'G']];
    check_equal(
        "parse_maze(\"#S#\\n# G\")",
        parse_maze("#S#\n# G"),
        expected,
    );
}

fn test_the_sample() {
    let maze = parse_maze(SAMPLE);
    check_equal("the number of rows", maze.len(), 6);
    let lengths: Vec<usize> = maze.iter().map(|row| row.len()).collect();
    check_equal("the lengths of the rows", lengths, vec![7; 6]);
    check_equal("maze[1][1]", maze[1][1], 'S');
    check_equal("maze[4][5]", maze[4][5], 'G');
    check_equal("maze[2][3]", maze[2][3], ' ');
}

fn main() {
    run_tests![test_a_single_row, test_two_rows, test_the_sample,];
}
