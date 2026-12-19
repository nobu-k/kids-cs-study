def check(data: list[int], expected: list[tuple[int, str]]) -> None:
    check_equal(f"read_rows({data})", read_rows(data), expected)


def test_one_row():
    check([0, 0, 1, 44, 4, 69, 109, 109, 97], [(300, "Emma")])


def test_two_rows():
    check([0, 0, 1, 44, 4, 69, 109, 109, 97, 0, 0, 0, 7, 2, 71, 111], [(300, "Emma"), (7, "Go")])


def test_an_empty_name_in_the_middle():
    check([0, 0, 0, 1, 1, 65, 0, 0, 0, 2, 0, 0, 0, 0, 3, 1, 67], [(1, "A"), (2, ""), (3, "C")])


def test_no_rows():
    check([], [])
