def check(number: int, expected: str) -> None:
    followers = [("fox", 2), ("river", 1), ("forest", 3)]
    check_equal(f"choose({followers}, {number})", choose(followers, number), expected)


def test_the_first_word():
    check(0, "fox")
    check(1, "fox")


def test_in_the_middle():
    check(2, "river")


def test_the_last_word():
    check(3, "forest")
    check(5, "forest")


def test_a_single_word():
    check_equal("choose([('owl', 1)], 0)", choose([("owl", 1)], 0), "owl")
