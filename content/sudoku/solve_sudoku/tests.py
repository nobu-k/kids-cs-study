HARD_PUZZLE = """\
4.....8.5
.3.......
...7.....
.2.....6.
....8.4..
....1....
...6.3.7.
5..2.....
1.4......"""

HARD_SOLUTION = """\
417369825
632158947
958724316
825437169
791586432
346912758
289643571
573291684
164875293"""


def test_the_sample():
    check_equal("solve_sudoku(sample)", solve_sudoku(SAMPLE), SAMPLE_SOLUTION)


def test_there_is_no_solution():
    text = SAMPLE.replace("53..7", "531.7")
    check_equal("solve_sudoku(text)", solve_sudoku(text), None)


def test_the_hard_puzzle():
    solution = solve_sudoku(HARD_PUZZLE)
    if solution:
        for puzzle_line, line in zip(HARD_PUZZLE.split("\n"), solution.split("\n")):
            print(" ".join(puzzle_line), "     ", " ".join(line))
    check_equal("solve_sudoku(hard)", solution, HARD_SOLUTION)
