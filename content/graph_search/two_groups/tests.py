def check_possible(graph: Graph) -> None:
    groups = graph.two_groups()
    if groups is None:
        raise CheckFailed("g.two_groups(): expected a list of groups, got None")
    check_equal("the number of nodes with a group", len(groups), len(graph))
    for node, group in enumerate(groups):
        if group not in (0, 1):
            raise CheckFailed(f"the group of node {node}: expected 0 or 1, got {group!r}")
        for neighbor in graph._neighbors[node]:
            if groups[neighbor] == group:
                raise CheckFailed(f"the neighbors {node} and {neighbor} are in the same group")


def test_two_neighbors():
    check_possible(undirected(2, [(0, 1)]))


def test_a_circle_with_an_even_length():
    check_possible(undirected(4, [(0, 1), (1, 2), (2, 3), (3, 0)]))


def test_a_circle_with_an_odd_length():
    g = undirected(3, [(0, 1), (1, 2), (2, 0)])
    check_equal("g.two_groups()", g.two_groups(), None)
    g = undirected(6, [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 1)])
    check_equal("g.two_groups()", g.two_groups(), None)


def test_several_components():
    check_possible(undirected(7, [(0, 1), (2, 3), (3, 4), (6, 5)]))


def test_a_problem_in_a_later_component():
    g = undirected(5, [(0, 1), (2, 3), (3, 4), (4, 2)])
    check_equal("g.two_groups()", g.two_groups(), None)


def test_a_tree():
    check_possible(undirected(7, [(0, 1), (0, 2), (1, 3), (1, 4), (2, 5), (2, 6)]))
