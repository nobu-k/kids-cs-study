DICTIONARY = {"the", "dog", "and", "cat", "mouse"}


def check(text: str, expected: list[str]) -> None:
    check_equal(f"unknown_words({text!r}, dictionary)", unknown_words(text, DICTIONARY), expected)


def test_all_words_are_right():
    check("The dog and the cat.", [])


def test_one_mistake():
    check("the dgo and the cat", ["dgo"])


def test_several_mistakes_in_the_order_of_the_text():
    check("The mose, the kat and the dog", ["mose", "kat"])


def test_the_same_mistake_twice():
    check("The dog and teh cat and teh mouse", ["teh"])


def test_an_empty_text():
    check("", [])
