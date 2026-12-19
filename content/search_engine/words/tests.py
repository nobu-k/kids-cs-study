def check(text: str, expected: list[str]) -> None:
    check_equal(f"words({text!r})", words(text), expected)


def test_a_sentence():
    check("Call me Ishmael.", ["call", "me", "ishmael"])


def test_several_signs_in_a_row():
    check("Wait... what?! A whale -- there!", ["wait", "what", "a", "whale", "there"])


def test_digits_belong_to_words():
    check("20,000 leagues in 1870", ["20", "000", "leagues", "in", "1870"])


def test_letters_from_everywhere():
    check("Čapek & Sōseki", ["čapek", "sōseki"])


def test_no_words():
    check("?!", [])
    check("", [])
