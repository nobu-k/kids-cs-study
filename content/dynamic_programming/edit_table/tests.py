def check_distance(a: str, b: str, expected: int) -> None:
    table = edit_table(a, b)
    check_equal(f"the number of rows of edit_table({a!r}, {b!r})", len(table), len(a) + 1)
    check_equal(f"the last entry of edit_table({a!r}, {b!r})", table[-1][-1], expected)


def test_the_example():
    check_equal(
        "edit_table('plan', 'lane')",
        edit_table("plan", "lane"),
        [
            [0, 1, 2, 3, 4],
            [1, 1, 2, 3, 4],
            [2, 1, 2, 3, 4],
            [3, 2, 1, 2, 3],
            [4, 3, 2, 1, 2],
        ],
    )


def test_one_change():
    check_distance("house", "mouse", 1)
    check_distance("cat", "cart", 1)
    check_distance("cart", "cat", 1)


def test_equal_words():
    check_distance("tree", "tree", 0)


def test_empty_words():
    check_distance("", "", 0)
    check_distance("", "abc", 3)
    check_distance("abc", "", 3)


def test_several_changes():
    check_distance("kitten", "sitting", 3)
    check_distance("sunday", "saturday", 3)


def test_long_words():
    check_distance("ab" * 100, "ba" * 100, 2)
