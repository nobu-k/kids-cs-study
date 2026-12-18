def test_a_single_row():
    check_equal('parse_maze("S G")', parse_maze("S G"), [["S", " ", "G"]])


def test_two_rows():
    expected = [["#", "S", "#"], ["#", " ", "G"]]
    check_equal('parse_maze("#S#\\n# G")', parse_maze("#S#\n# G"), expected)


def test_the_sample():
    maze = parse_maze(SAMPLE)
    check_equal("the number of rows", len(maze), 6)
    check_equal("the lengths of the rows", [len(row) for row in maze], [7] * 6)
    check_equal("maze[1][1]", maze[1][1], "S")
    check_equal("maze[4][5]", maze[4][5], "G")
    check_equal("maze[2][3]", maze[2][3], " ")
