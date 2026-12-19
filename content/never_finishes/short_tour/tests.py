def check(places: list[tuple[int, int]], longest: float) -> None:
    """Checks that the tour visits every place once, and that it is not longer than `longest`."""
    order = list(short_tour(places))
    check_equal(f"the first place of the tour {order}", order[:1], [0])
    check_equal(f"the places of the tour {order}, sorted", sorted(order), list(range(len(places))))
    length = tour_length(places, order)
    if length > longest + 0.001:
        raise CheckFailed(f"the tour {order} is too long:\n  at most {longest}\n  but it has {length:.0f}")


def test_one_place():
    check([(5, 5)], 0)


def test_there_and_back():
    check([(0, 0), (3, 4)], 10)


def test_along_a_street():
    check([(0, 0), (30, 0), (10, 0), (20, 0)], 60)


def test_around_a_square():
    check([(0, 0), (10, 10), (0, 10), (10, 0)], 40)


def test_seven_places():
    check(many_places(7), 380)


def many_places(count: int) -> list[tuple[int, int]]:
    """Places that look as if they were at random."""
    return [((i * 7919 + 13) % 101, (i * 4729 + 50) % 97) for i in range(count)]


def test_40_places():
    check_finishes("places", [6, 7, 8, 9, 40], lambda count: len(short_tour(many_places(count))), 40)
    check(many_places(40), 800)
