def check(entries: dict[str, tuple[str, int]], key: str, now: int, expected: str | None) -> None:
    check_equal(f"get_fresh({entries}, {key!r}, {now})", get_fresh(entries, key, now), expected)


def test_still_fresh():
    check({"session:7": ("Ana", 1000), "weather": ("rain", 400)}, "session:7", 500, "Ana")


def test_expired():
    check({"session:7": ("Ana", 1000), "weather": ("rain", 400)}, "weather", 500, None)


def test_exactly_at_the_end():
    check({"a": ("x", 10)}, "a", 10, None)
    check({"a": ("x", 10)}, "a", 9, "x")


def test_unknown():
    check({"a": ("x", 10)}, "b", 1, None)
