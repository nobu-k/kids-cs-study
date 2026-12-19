def check(bits: str, tree: Branch, expected: str) -> None:
    check_equal(f"decode({bits!r}, {describe(tree)})", decode(bits, tree), expected)


def test_the_example():
    check("01101110100010101101110", sample_tree(), "abracadabra")


def test_one_letter():
    check("101", sample_tree(), "d")


def test_the_same_letter_twice():
    check("111111", sample_tree(), "rr")
    check("00", sample_tree(), "aa")


def test_another_tree():
    check("0001", Branch(Branch(Leaf("b"), Leaf("c")), Leaf("a")), "bc")


def test_no_bits():
    check("", sample_tree(), "")
