def check(matches: int, pages: int, expected: str) -> None:
    check_equal(f"scan_or_index({matches}, {pages})", scan_or_index(matches, pages), expected)


def test_one_row():
    check(1, 10000, "index")


def test_a_few_rows():
    check(500, 10000, "index")


def test_most_rows():
    check(800000, 10000, "scan")


def test_both_cost_the_same():
    check(300, 300, "scan")


def test_no_rows():
    check(0, 5, "index")
