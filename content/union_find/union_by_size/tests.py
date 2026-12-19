def check(
    unions: list[tuple[int, int]], expected_parents: list[int], expected_sizes: dict[int, int]
) -> None:
    """Performs the unions and compares the parents, and the sizes of the roots."""
    parents = list(range(len(expected_parents)))
    sizes = [1] * len(parents)
    for a, b in unions:
        union_by_size(parents, sizes, a, b)
    check_equal(f"the parents after the unions {unions}", parents, expected_parents)
    root_sizes = {root: sizes[root] for root in range(len(parents)) if parents[root] == root}
    check_equal(f"the sizes of the roots after the unions {unions}", root_sizes, expected_sizes)


def test_the_same_size():
    check([(0, 1)], [0, 0, 2], {0: 2, 2: 1})
    check([(1, 0)], [1, 1, 2], {1: 2, 2: 1})


def test_the_second_tree_is_smaller():
    check([(0, 1), (1, 2)], [0, 0, 0], {0: 3})


def test_the_first_tree_is_smaller():
    check([(0, 1), (2, 1)], [0, 0, 0], {0: 3})


def test_two_larger_trees():
    check([(0, 1), (2, 3), (2, 4), (1, 4)], [2, 0, 2, 2, 2], {2: 5})


def test_the_result():
    parents, sizes = [0, 1, 2], [1, 1, 1]
    check_equal("uniting two groups", union_by_size(parents, sizes, 0, 1), True)
    check_equal("uniting them again", union_by_size(parents, sizes, 1, 0), False)
    check_equal("the sizes after that", sizes[0], 2)


def test_the_trees_stay_low():
    count = 1024
    parents, sizes = list(range(count)), [1] * count
    for element in range(1, count):
        union_by_size(parents, sizes, element, element - 1)
    steps = 0
    for element in range(count):
        while parents[element] != element:
            element = parents[element]
            steps += 1
    check_equal("all elements together are at most 10240 steps from the root", steps <= 10240, True)
