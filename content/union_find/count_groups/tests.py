def check(parents: list[int], expected: int) -> None:
    check_equal(f"count_groups({parents})", count_groups(parents), expected)


def test_the_example():
    check([1, 1, 1, 2, 5, 5, 6], 3)


def test_each_element_is_a_group():
    check([0, 1, 2, 3], 4)


def test_one_group():
    check([0, 0, 1, 2, 3], 1)


def test_no_elements():
    check([], 0)


def test_after_unions():
    parents = list(range(10))
    for a, b in [(0, 1), (1, 2), (2, 0), (5, 6), (6, 9)]:
        union(parents, a, b)
    check(parents, 6)
