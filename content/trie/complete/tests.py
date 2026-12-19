WORDS = ["in", "tea", "team", "ten", "to"]


def check(beginning: str, expected: list[str]) -> None:
    what = f"complete({beginning!r}) with the words {WORDS}"
    check_equal(what, trie_of(WORDS).complete(beginning), expected)


def test_some_letters():
    check("te", ["tea", "team", "ten"])
    check("i", ["in"])


def test_a_complete_word():
    check("tea", ["tea", "team"])
    check("to", ["to"])


def test_no_such_word():
    check("x", [])
    check("tex", [])


def test_no_letters():
    check("", WORDS)
