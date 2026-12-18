def test_positive_weights():
    check_equal("g.bellman_ford(0)", sample().bellman_ford(0), [0, 3, 1, 8])


def test_a_negative_weight():
    g = graph_of(3, [(0, 1, 2), (0, 2, 3), (2, 1, -2)])
    check_equal("g.bellman_ford(0)", g.bellman_ford(0), [0, 1, 3])


def test_nodes_that_cannot_be_reached():
    g = graph_of(4, [(0, 1, -5), (2, 1, -9), (2, 3, 1)])
    check_equal("g.bellman_ford(0)", g.bellman_ford(0), [0, -5, None, None])


def test_a_way_that_needs_all_rounds():
    # The way leads from 5 down to 0.
    g = graph_of(6, [(5, 4, 1), (4, 3, 2), (3, 2, -4), (2, 1, 3), (1, 0, 1)])
    check_equal("g.bellman_ford(5)", g.bellman_ford(5), [3, 2, -1, 3, 1, 0])


def test_a_cycle_whose_length_is_not_negative():
    g = graph_of(3, [(0, 1, 4), (1, 2, -3), (2, 0, -1)])
    check_equal("g.bellman_ford(0)", g.bellman_ford(0), [0, 4, 1])


def test_many_roads():
    g = many_roads()
    distances = g.bellman_ford(0)
    for goal, expected in enumerate(distances_by_trying(g, 0)):
        check_equal(f"the distance from 0 to {goal}", distances[goal], expected)
