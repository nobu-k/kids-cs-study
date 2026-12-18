def test_a_corridor():
    drawn = draw_path(maze_of("S  G"), [(0, 0), (0, 1), (0, 2), (0, 3)])
    check_equal("the drawn way", drawn, "S..G")


def test_around_a_corner():
    drawn = draw_path(maze_of("S #\n# G"), [(0, 0), (0, 1), (1, 1), (1, 2)])
    check_equal("the drawn way", drawn, "S.#\n#.G")


def test_start_next_to_the_goal():
    drawn = draw_path(maze_of(" SG "), [(0, 1), (0, 2)])
    check_equal("the drawn way", drawn, " SG ")


def test_the_maze_does_not_change():
    maze = maze_of("S G")
    draw_path(maze, [(0, 0), (0, 1), (0, 2)])
    check_equal("the maze after drawing", maze, [["S", " ", "G"]])


def test_the_sample():
    path = [(1, 1), (1, 2), (1, 3), (2, 3), (3, 3), (3, 4), (3, 5), (4, 5)]
    expected = "#######\n#S..# #\n# #.# #\n# #...#\n# ###G#\n#######"
    check_equal("the drawn way", draw_path(maze_of(SAMPLE), path), expected)
