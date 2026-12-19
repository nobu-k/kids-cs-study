def check(
    parents: list[int], element: int, expected_root: int, expected_parents: list[int]
) -> None:
    what = f"find_and_shorten({parents}, {element})"
    result = list(parents)
    check_equal(what, find_and_shorten(result, element), expected_root)
    check_equal(f"the parents after {what}", result, expected_parents)


def test_the_example():
    check([0, 1, 1, 2, 3], 4, 1, [0, 1, 1, 1, 1])


def test_only_the_elements_on_the_way_change():
    check([0, 0, 1, 2, 2, 4], 3, 0, [0, 0, 0, 0, 2, 4])


def test_a_root():
    check([0, 0, 1], 0, 0, [0, 0, 1])


def test_a_child_of_the_root():
    check([0, 0, 1], 1, 0, [0, 0, 1])


def test_a_long_chain():
    count = 5000
    parents = [0] + list(range(count - 1))
    check_equal("the root", find_and_shorten(parents, count - 1), 0)
    check_equal("every element points to the root", set(parents), {0})
