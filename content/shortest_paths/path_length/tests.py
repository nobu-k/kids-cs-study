def check(path: list[int], expected: int | None) -> None:
    check_equal(f"g.path_length({path})", sample().path_length(path), expected)


def test_one_edge():
    check([0, 2], 1)
    check([2, 3], 8)


def test_several_edges():
    check([0, 1, 3], 9)
    check([0, 2, 1, 3], 8)


def test_one_node():
    check([2], 0)


def test_an_edge_is_missing():
    check([0, 3], None)
    check([0, 2, 0], None)
    check([3, 2, 1], None)
