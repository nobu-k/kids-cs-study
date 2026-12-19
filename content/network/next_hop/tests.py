TABLE = [("10.7.", "Hamburg"), ("", "Paris"), ("10.", "Berlin")]


def check(address: str, expected: str) -> None:
    check_equal(f"next_hop({TABLE}, {address!r})", next_hop(TABLE, address), expected)


def test_the_longest_one_wins():
    check("10.7.0.5", "Hamburg")


def test_a_shorter_one():
    check("10.9.1.1", "Berlin")
    check("10.70.1.1", "Berlin")


def test_everything_else():
    check("99.1.2.3", "Paris")
