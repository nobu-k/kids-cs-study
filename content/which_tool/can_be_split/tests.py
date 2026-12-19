def check(text: str, all_words: str, expected: bool) -> None:
    words = all_words.split()
    check_equal(f"can_be_split({text!r}, {words})", can_be_split(text, words), expected)


def test_two_words():
    check("goodmorning", "good morning night", True)


def test_one_word():
    check("hello", "hello", True)


def test_unknown_words():
    check("goodevening", "good morning night", False)
    check("goodmorningx", "good morning night", False)


def test_a_word_can_occur_twice():
    check("byebye", "bye", True)


def test_the_longest_word_is_a_dead_end():
    check("themen", "the them men", True)
    check("carpetsit", "carpet carpets sit", True)


def test_the_shortest_word_is_a_dead_end():
    check("carpetsit", "car carpet sit", True)


def test_an_empty_text():
    check("", "good morning", True)


def test_many_possibilities():
    text = "na" * 26 + "batman"
    words = ["na", "nana", "nanana", "bat"]
    check_fast("can_be_split with many possibilities", lambda: can_be_split(text, words))
    check_equal(f"can_be_split({text!r}, {words})", can_be_split(text, words), False)
