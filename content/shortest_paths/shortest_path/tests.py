def test_previous_nodes_of_the_sample():
    check_equal("g._previous_nodes(0)", sample()._previous_nodes(0), [None, 2, 0, 1])


def test_the_way_through_the_sample():
    check_equal("g.shortest_path(0, 3)", sample().shortest_path(0, 3), [0, 2, 1, 3])
    check_equal("g.shortest_path(0, 1)", sample().shortest_path(0, 1), [0, 2, 1])


def test_there_is_no_way():
    check_equal("g.shortest_path(3, 0)", sample().shortest_path(3, 0), None)


def test_start_and_goal_are_the_same():
    check_equal("g.shortest_path(2, 2)", sample().shortest_path(2, 2), [2])


def test_a_direct_edge_that_is_a_detour():
    g = graph_of(5, [(0, 4, 10), (0, 1, 2), (1, 2, 2), (2, 3, 2), (3, 4, 2)])
    check_equal("g.shortest_path(0, 4)", g.shortest_path(0, 4), [0, 1, 2, 3, 4])


def test_the_ways_are_as_long_as_the_distances():
    g = many_roads()
    weights = {(a, edge.target): edge.weight for a in range(60) for edge in g._edges[a]}
    for goal, distance in enumerate(distances_by_trying(g, 0)):
        path = g.shortest_path(0, goal)
        length = sum(weights[path[i - 1], path[i]] for i in range(1, len(path)))
        check_equal(f"the length of the way {path}", length, distance)
