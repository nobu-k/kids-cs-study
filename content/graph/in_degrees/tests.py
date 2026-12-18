def test_in_degrees_of_the_sample():
    check_equal("g.in_degrees()", sample().in_degrees(), [0, 1, 1, 2, 2])


def test_in_degrees_without_edges():
    check_equal("g.in_degrees()", Graph(3).in_degrees(), [0, 0, 0])


def test_all_edges_lead_to_one_node():
    g = graph_with([[2], [2], [], [2]])
    check_equal("g.in_degrees()", g.in_degrees(), [0, 0, 3, 0])


def test_an_edge_to_the_node_itself():
    g = graph_with([[0, 1], []])
    check_equal("g.in_degrees()", g.in_degrees(), [1, 1])
