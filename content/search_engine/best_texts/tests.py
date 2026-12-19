def check(scores, count, expected):
    check_equal(f"best_texts({scores}, {count})", best_texts(scores, count), expected)


def test_the_best_three():
    check([7, 0, 9, 2, 9], 3, [2, 4, 0])


def test_fewer_than_wanted():
    check([0, 3, 0], 10, [1])


def test_all_are_equal():
    check([4, 4, 4, 4], 2, [0, 1])


def test_nothing_fits():
    check([0, 0], 5, [])
