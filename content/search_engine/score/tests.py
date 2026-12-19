def check(word_counts: list[tuple[int, int]], texts: int, expected: float) -> None:
    check_close(f"score({word_counts}, {texts})", score(word_counts, texts), expected)


def test_a_rare_word():
    check([(1, 8)], 1024, 7.0)


def test_a_word_that_is_everywhere():
    check([(50, 1024)], 1024, 0.0)


def test_the_whale_and_the_ship():
    check([(20, 1024), (3, 8), (1, 256)], 1024, 23.0)


def test_the_word_is_missing_in_this_text():
    check([(0, 8), (2, 256)], 1024, 4.0)


def test_not_a_power_of_two():
    check([(1, 3)], 10, 1.7369655941662063)
