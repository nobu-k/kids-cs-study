def test_one_key_fits_best():
    result = attention([3, 0], [[1, 0], [0, 1], [0, 0]], [10, 20, 30])
    check_close("attention([3, 0], [[1, 0], [0, 1], [0, 0]], [10, 20, 30])", round(result, 3), 11.358)


def test_a_very_clear_question():
    result = attention([100, 0], [[0, 1], [1, 0]], [10, 20])
    check_close("attention([100, 0], [[0, 1], [1, 0]], [10, 20])", result, 20)


def test_all_keys_are_equal():
    result = attention([1, 2], [[1, 1], [1, 1]], [10, 20])
    check_close("attention([1, 2], [[1, 1], [1, 1]], [10, 20])", result, 15)
