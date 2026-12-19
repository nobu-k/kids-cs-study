def check(
    parents: list[int], a: int, b: int, expected_result: bool, expected_groups: list[list[int]]
) -> None:
    what = f"union({parents}, {a}, {b})"
    result = list(parents)
    check_equal(what, union(result, a, b), expected_result)
    check_equal(f"{what} changes the parents to {result}. The groups", groups_of(result), expected_groups)


def test_two_single_elements():
    check([0, 1, 2], 0, 2, True, [[0, 2], [1]])


def test_the_example():
    check([1, 1, 1, 2, 5, 5], 3, 4, True, [[0, 1, 2, 3, 4, 5]])


def test_the_same_group():
    check([1, 1, 1, 2, 5, 5], 0, 3, False, [[0, 1, 2, 3], [4, 5]])


def test_an_element_with_itself():
    check([0, 1], 1, 1, False, [[0], [1]])


def test_neither_element_is_a_root():
    check([0, 0, 1, 3, 3, 4, 6], 2, 5, True, [[0, 1, 2, 3, 4, 5], [6]])


def test_several_unions():
    parents = list(range(8))
    for a, b in [(0, 1), (2, 3), (4, 5), (1, 3), (5, 7)]:
        union(parents, a, b)
    check_equal("the groups after five unions", groups_of(parents), [[0, 1, 2, 3], [4, 5, 7], [6]])
