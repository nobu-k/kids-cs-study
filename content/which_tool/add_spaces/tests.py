def check(text: str, all_words: str, expected: str | None) -> None:
    words = all_words.split()
    check_equal(f"add_spaces({text!r}, {words})", add_spaces(text, words), expected)


def test_two_words():
    check("goodmorning", "good morning night", "good morning")


def test_one_word():
    check("hello", "hello", "hello")


def test_unknown_words():
    check("goodevening", "good morning night", None)
    check("goodmorningx", "good morning night", None)


def test_a_word_can_occur_twice():
    check("byebye", "bye", "bye bye")


def test_the_longest_word_is_a_dead_end():
    check("themen", "the them men", "the men")
    check("carpetsit", "carpet carpets sit", "carpet sit")


def test_the_shortest_word_is_a_dead_end():
    check("carpetsit", "car carpet sit", "carpet sit")


def test_an_empty_text():
    check("", "good morning", "")


def test_many_possibilities():
    text = "na" * 26 + "batman"
    words = ["na", "nana", "nanana", "bat"]
    check_fast("add_spaces with many possibilities", lambda: add_spaces(text, words))
    check_equal(f"add_spaces({text!r}, {words})", add_spaces(text, words), None)
