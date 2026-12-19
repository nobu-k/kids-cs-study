WORDS = ["in", "tea", "team", "to"]


def check(word: str, expected: bool) -> None:
    check_equal(f"contains({word!r}) with the words {WORDS}", trie_of(WORDS).contains(word), expected)


def test_words_in_the_trie():
    check("in", True)
    check("team", True)


def test_a_word_inside_of_another_one():
    check("tea", True)


def test_only_the_beginning_of_a_word():
    check("te", False)
    check("i", False)


def test_unknown_letters():
    check("tx", False)
    check("inn", False)


def test_no_letters():
    check("", False)


def test_an_empty_trie():
    check_equal("contains('a') without words", Trie().contains("a"), False)
