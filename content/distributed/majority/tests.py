def check(votes: list[str], computers: int, expected: str | None) -> None:
    check_equal(f"majority({votes}, {computers})", majority(votes, computers), expected)


def test_everybody_votes():
    check(["blue", "red", "blue", "blue", "red"], 5, "blue")


def test_some_votes_are_missing():
    check(["blue", "blue", "blue"], 5, "blue")
    check(["red", "red"], 5, None)


def test_exactly_half_is_not_enough():
    check(["red", "red", "blue", "blue"], 4, None)


def test_no_votes():
    check([], 3, None)
