def check(own, message, expected):
    check_equal(f"receive({own}, {message})", receive(own, message), expected)


def test_the_message_is_later():
    check(1, 2, 3)
    check(0, 10, 11)


def test_the_own_counter_is_later():
    check(7, 2, 8)


def test_the_same_time():
    check(4, 4, 5)
