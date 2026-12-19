def check(line: str, expected: list[str]) -> None:
    check_equal(f"split_line({line!r})", split_line(line), expected)


def test_simple_words():
    check("copy a.txt b.txt", ["copy", "a.txt", "b.txt"])


def test_a_name_with_a_space():
    check("copy \"my letter.txt\" backup", ["copy", "my letter.txt", "backup"])


def test_several_spaces():
    check("  list   -l ", ["list", "-l"])


def test_marks_in_the_middle_of_a_word():
    check("open my\" \"letter.txt", ["open", "my letter.txt"])


def test_an_empty_line():
    check("", [])
