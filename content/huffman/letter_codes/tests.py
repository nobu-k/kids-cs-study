def check(tree: Branch, expected: dict[str, str]) -> None:
    check_equal(f"letter_codes of the tree {describe(tree)}", letter_codes(tree), expected)


def test_two_letters():
    check(Branch(Leaf("y"), Leaf("x")), {"y": "0", "x": "1"})


def test_three_letters():
    check(Branch(Branch(Leaf("b"), Leaf("c")), Leaf("a")), {"b": "00", "c": "01", "a": "1"})


def test_the_example():
    check(sample_tree(), SAMPLE_CODES)
