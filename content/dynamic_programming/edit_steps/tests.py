def check(a: str, b: str, expected: list[str]) -> None:
    steps = edit_steps(a, b, edit_table(a, b))
    check_equal(f"edit_steps({a!r}, {b!r}, table)", steps, expected)


def test_the_example():
    check("plan", "lane", ["delete p", "keep l", "keep a", "keep n", "insert e"])


def test_a_replaced_letter():
    check("house", "mouse", ["replace h by m", "keep o", "keep u", "keep s", "keep e"])


def test_equal_words():
    check("ab", "ab", ["keep a", "keep b"])


def test_only_insertions():
    check("", "up", ["insert u", "insert p"])


def test_only_deletions():
    check("up", "", ["delete u", "delete p"])


def test_several_changes():
    check(
        "kitten",
        "sitting",
        [
            "replace k by s",
            "keep i",
            "keep t",
            "keep t",
            "replace e by i",
            "keep n",
            "insert g",
        ],
    )
