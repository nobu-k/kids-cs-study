def test_the_first_one():
    for a in (0, 1):
        for b in (0, 1):
            check_equal(f"choose({a}, {b}, 0)", choose(a, b, 0), a)


def test_the_second_one():
    for a in (0, 1):
        for b in (0, 1):
            check_equal(f"choose({a}, {b}, 1)", choose(a, b, 1), b)
