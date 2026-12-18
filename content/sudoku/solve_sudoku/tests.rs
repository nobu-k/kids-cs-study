const HARD_PUZZLE: &str = "\
4.....8.5
.3.......
...7.....
.2.....6.
....8.4..
....1....
...6.3.7.
5..2.....
1.4......";

const HARD_SOLUTION: &str = "\
417369825
632158947
958724316
825437169
791586432
346912758
289643571
573291684
164875293";

fn test_the_sample() {
    let solution = solve_sudoku(SAMPLE);
    check_equal(
        "solve_sudoku(sample)",
        solution.as_deref(),
        Some(SAMPLE_SOLUTION),
    );
}

fn test_there_is_no_solution() {
    let text = SAMPLE.replace("53..7", "531.7");
    check_equal("solve_sudoku(&text)", solve_sudoku(&text), None);
}

fn test_the_hard_puzzle() {
    let solution = solve_sudoku(HARD_PUZZLE).unwrap_or_default();
    for (puzzle_line, line) in HARD_PUZZLE.lines().zip(solution.lines()) {
        println!("{puzzle_line}      {line}");
    }
    check_equal("solve_sudoku(hard)", solution.as_str(), HARD_SOLUTION);
}

fn main() {
    run_tests![
        test_the_sample,
        test_there_is_no_solution,
        test_the_hard_puzzle,
    ];
}
