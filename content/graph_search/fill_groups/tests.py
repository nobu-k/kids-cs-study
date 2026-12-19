def check(graph: Graph, start: int, expected: list[int | None]) -> None:
    groups: list[int | None] = [None] * len(graph)
    check_equal(f"g._fill_groups({start}, groups)", graph._fill_groups(start, groups), True)
    check_equal(f"the groups after g._fill_groups({start}, groups)", groups, expected)


def check_impossible(graph: Graph) -> None:
    check_equal("g._fill_groups(0, groups)", graph._fill_groups(0, [None] * len(graph)), False)


def test_two_neighbors():
    check(undirected(2, [(0, 1)]), 0, [0, 1])
    check(undirected(2, [(0, 1)]), 1, [1, 0])


def test_a_circle_with_an_even_length():
    check(undirected(4, [(0, 1), (1, 2), (2, 3), (3, 0)]), 0, [0, 1, 0, 1])


def test_a_circle_with_an_odd_length():
    check_impossible(undirected(3, [(0, 1), (1, 2), (2, 0)]))
    check_impossible(undirected(6, [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 1)]))


def test_a_tree():
    check(undirected(6, [(0, 1), (0, 2), (1, 3), (1, 4), (2, 5)]), 0, [0, 1, 1, 0, 0, 0])


def test_nodes_that_cannot_be_reached():
    check(undirected(4, [(0, 1), (2, 3)]), 0, [0, 1, None, None])
