def check(counts: dict[str, int], expected: str) -> None:
    check_equal(f"build_tree({counts})", describe(build_tree(counts)), expected)


def test_two_letters():
    check({"x": 3, "y": 1}, "(y x)")


def test_a_frequent_letter_is_at_the_top():
    check({"a": 5, "b": 1, "c": 1}, "((b c) a)")


def test_four_equal_counts():
    check({"a": 1, "b": 1, "c": 1, "d": 1}, "((a b) (c d))")


def test_the_order_of_the_dictionary_does_not_matter():
    check({"d": 1, "b": 1, "a": 1, "c": 1}, "((a b) (c d))")


def test_abracadabra():
    check({"a": 5, "b": 2, "r": 2, "c": 1, "d": 1}, "(a ((c d) (b r)))")


def test_each_letter_is_twice_as_frequent():
    check({"a": 1, "b": 2, "c": 4, "d": 8, "e": 16}, "((((a b) c) d) e)")
