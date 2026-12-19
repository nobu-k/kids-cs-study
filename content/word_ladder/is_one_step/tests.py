def check(a: str, b: str, expected: bool) -> None:
    check_equal(f'is_one_step("{a}", "{b}")', is_one_step(a, b), expected)


def test_one_letter_is_different():
    check("cold", "cord", True)
    check("cold", "bold", True)
    check("word", "wore", True)


def test_several_letters_are_different():
    check("cold", "card", False)
    check("cold", "warm", False)


def test_the_same_word():
    check("cold", "cold", False)


def test_the_same_letters_in_another_order():
    check("salt", "slat", False)


def test_different_lengths():
    check("cold", "colds", False)
    check("old", "cold", False)
    check("cold", "cords", False)
