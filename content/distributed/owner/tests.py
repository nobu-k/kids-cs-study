def check(place: int, expected: int) -> None:
    check_equal(f"owner([10, 35, 70], {place})", owner([10, 35, 70], place), expected)


def test_the_next_one():
    check(20, 35)
    check(36, 70)


def test_exactly_there():
    check(70, 70)
    check(10, 10)


def test_once_around():
    check(90, 10)
    check(0, 10)


def test_a_new_computer():
    before = [owner([10, 35, 70], place) for place in range(100)]
    after = [owner([10, 35, 50, 70], place) for place in range(100)]
    moved = [place for place in range(100) if before[place] != after[place]]
    check_equal("what moves if a computer is added at 50", moved, list(range(36, 51)))
