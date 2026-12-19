def check(parents: list[int], element: int, expected: int) -> None:
    check_equal(f"find({parents}, {element})", find(parents, element), expected)


def test_a_root():
    check([1, 1, 1, 2, 5, 5], 1, 1)
    check([1, 1, 1, 2, 5, 5], 5, 5)


def test_the_parent_is_the_root():
    check([1, 1, 1, 2, 5, 5], 0, 1)
    check([1, 1, 1, 2, 5, 5], 4, 5)


def test_several_steps():
    check([1, 1, 1, 2, 5, 5], 3, 1)
    check([0, 0, 1, 2, 3, 4], 5, 0)


def test_an_element_without_others():
    check([0, 1, 2], 1, 1)


def test_the_list_does_not_change():
    parents = [0, 0, 1, 2]
    find(parents, 3)
    check_equal("the parents after find", parents, [0, 0, 1, 2])
