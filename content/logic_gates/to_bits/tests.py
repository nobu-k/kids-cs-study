def test_thirteen():
    check_equal("to_bits(13, 4)", to_bits(13, 4), [1, 0, 1, 1])


def test_small_numbers():
    check_equal("to_bits(0, 4)", to_bits(0, 4), [0, 0, 0, 0])
    check_equal("to_bits(1, 4)", to_bits(1, 4), [1, 0, 0, 0])


def test_eight_bits():
    check_equal("to_bits(255, 8)", to_bits(255, 8), [1] * 8)
    check_equal("to_bits(200, 8)", to_bits(200, 8), [0, 0, 0, 1, 0, 0, 1, 1])
