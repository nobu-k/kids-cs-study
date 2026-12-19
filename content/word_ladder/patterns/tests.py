def check(word: str, expected: list[str]) -> None:
    check_equal(f'patterns("{word}")', patterns(word), expected)


def test_a_word_with_four_letters():
    check("cold", ["_old", "c_ld", "co_d", "col_"])


def test_a_short_word():
    check("a", ["_"])
    check("no", ["_o", "n_"])


def test_the_same_letter_twice():
    check("ball", ["_all", "b_ll", "ba_l", "bal_"])
