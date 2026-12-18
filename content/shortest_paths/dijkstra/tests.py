def test_the_sample():
    check_equal("g.dijkstra(0)", sample().dijkstra(0), [0, 3, 1, 8])


def test_nodes_that_cannot_be_reached():
    check_equal("g.dijkstra(1)", sample().dijkstra(1), [None, 0, None, 5])


def test_the_way_with_more_steps_is_shorter():
    g = graph_of(5, [(0, 4, 10), (0, 1, 2), (1, 2, 2), (2, 3, 2), (3, 4, 2)])
    check_equal("g.dijkstra(0)", g.dijkstra(0), [0, 2, 4, 6, 8])


def test_an_improvement_must_reach_the_nodes_behind():
    # 1 is found with distance 5 first, then with 2. That improves 2 and 3 as well.
    g = graph_of(5, [(0, 1, 5), (0, 4, 1), (4, 1, 1), (1, 2, 1), (2, 3, 1)])
    check_equal("g.dijkstra(0)", g.dijkstra(0), [0, 2, 3, 4, 1])


def test_edges_without_costs():
    g = graph_of(3, [(0, 1, 0), (1, 2, 0), (2, 0, 0)])
    check_equal("g.dijkstra(0)", g.dijkstra(0), [0, 0, 0])


def test_a_single_node():
    check_equal("g.dijkstra(0)", Graph(1).dijkstra(0), [0])


def test_many_roads():
    g = many_roads()
    for start in (0, 17, 42):
        distances = g.dijkstra(start)
        for goal, expected in enumerate(distances_by_trying(g, start)):
            check_equal(f"the distance from {start} to {goal}", distances[goal], expected)
