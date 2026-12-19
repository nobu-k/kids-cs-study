def check(low: int, high: int, expected: list[int]) -> None:
    check_equal(f"between({text_of(example())}, {low}, {high})", between(example(), low, high), expected)


def test_two_children():
    check(30, 60, [30, 35, 40, 50, 60])


def test_everything():
    check(0, 99, [5, 10, 20, 30, 35, 40, 50, 60, 70])


def test_inside_of_one_leaf():
    check(31, 39, [35])


def test_only_the_root():
    check(15, 25, [20])


def test_nothing():
    check(41, 49, [])


def test_skips_the_other_children():
    # The keys 36 are at wrong places. Who reads only the right child does not notice them.
    tree = Node([20, 50], [Node([36]), Node([30, 35, 40]), Node([36])])
    check_equal(f"between({text_of(tree)}, 30, 40)", between(tree, 30, 40), [30, 35, 40])


def test_three_levels():
    left = Node([10], [Node([1, 2]), Node([11, 12])])
    right = Node([30], [Node([21, 22]), Node([31, 32])])
    tree = Node([20], [left, right])
    check_equal(f"between({text_of(tree)}, 12, 30)", between(tree, 12, 30), [12, 20, 21, 22, 30])
