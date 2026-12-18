def test_a_way_with_several_steps():
    g = directed(4, [(0, 1), (1, 2), (2, 3)])
    check_equal("g.path(0, 3)", g.path(0, 3), [0, 1, 2, 3])
    check_equal("g.path(1, 2)", g.path(1, 2), [1, 2])


def test_the_shortest_way():
    check_equal("g.path(0, 3)", sample().path(0, 3), [0, 1, 3])
    check_equal("g.path(0, 4)", sample().path(0, 4), [0, 1, 4])


def test_start_and_goal_are_the_same():
    check_equal("g.path(2, 2)", sample().path(2, 2), [2])


def test_there_is_no_way():
    check_equal("g.path(3, 0)", sample().path(3, 0), None)
    check_equal("g.path(2, 1)", sample().path(2, 1), None)


def test_a_way_in_both_directions():
    g = undirected(6, [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 0)])
    check_equal("g.path(0, 2)", g.path(0, 2), [0, 1, 2])
    check_equal("g.path(2, 0)", g.path(2, 0), [2, 1, 0])
    check_equal("g.path(0, 4)", g.path(0, 4), [0, 5, 4])
