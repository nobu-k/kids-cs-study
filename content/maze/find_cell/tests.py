def test_find_the_start():
    check_equal('find_cell(maze, "S")', find_cell(maze_of(SAMPLE), "S"), (1, 1))


def test_find_the_goal():
    check_equal('find_cell(maze, "G")', find_cell(maze_of(SAMPLE), "G"), (4, 5))


def test_the_first_and_the_last_cell():
    maze = maze_of("S  \n  G")
    check_equal('find_cell(maze, "S")', find_cell(maze, "S"), (0, 0))
    check_equal('find_cell(maze, "G")', find_cell(maze, "G"), (1, 2))


def test_the_character_is_missing():
    check_equal('find_cell(maze, "G")', find_cell(maze_of("S #"), "G"), None)
