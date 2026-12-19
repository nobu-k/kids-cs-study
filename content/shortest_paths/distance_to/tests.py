def test_the_sample():
    check_equal("g.distance_to(0, 1)", sample().distance_to(0, 1), (3, [0, 2, 1]))
    check_equal("g.distance_to(0, 3)", sample().distance_to(0, 3), (8, [0, 2, 1, 3]))


def test_nodes_behind_the_goal_are_not_visited():
    g = graph_of(5, [(0, 1, 1), (1, 2, 1), (2, 3, 1), (3, 4, 1)])
    check_equal("g.distance_to(0, 2)", g.distance_to(0, 2), (2, [0, 1, 2]))


def test_the_goal_cannot_be_reached():
    check_equal("g.distance_to(1, 2)", sample().distance_to(1, 2), (None, [1, 3]))


def test_start_and_goal_are_the_same():
    check_equal("g.distance_to(2, 2)", sample().distance_to(2, 2), (0, [2]))


def test_many_roads():
    g = many_roads()
    for goal, expected in enumerate(distances_by_trying(g, 0)):
        distance, visited = g.distance_to(0, goal)
        check_equal(f"the distance from 0 to {goal}", distance, expected)
        check_equal(f"the last visited node on the way to {goal}", visited[-1], goal)
