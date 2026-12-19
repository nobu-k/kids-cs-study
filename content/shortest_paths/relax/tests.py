def check(
    before: list[int | None],
    source: int,
    edge: tuple[int, int],
    after: list[int | None],
    improved: bool,
) -> None:
    """Relaxes an edge, given as (target, weight)."""
    distances = list(before)
    result = Graph(len(before))._relax(distances, source, Edge(*edge))
    what = f"after relaxing the edge from {source} to {edge[0]} with weight {edge[1]}"
    check_equal(f"the distances {before} {what}", distances, after)
    check_equal("the returned value", result, improved)


def test_a_shorter_way():
    check([0, 4, 1], 2, (1, 2), [0, 3, 1], True)


def test_a_longer_way():
    check([0, 4, 1], 2, (1, 7), [0, 4, 1], False)


def test_a_way_of_the_same_length():
    check([0, 4, 1], 2, (1, 3), [0, 4, 1], False)


def test_the_first_way_to_a_node():
    check([0, None, 1], 2, (1, 9), [0, 10, 1], True)


def test_the_source_has_not_been_reached():
    check([0, 4, None], 2, (1, 2), [0, 4, None], False)
    check([0, None, None], 2, (1, 2), [0, None, None], False)


def test_a_negative_weight():
    check([0, 4, 5], 2, (1, -3), [0, 2, 5], True)
