WORDS = ["in", "tea", "ten", "to"]


def check(text: str, expected: list[str] | None) -> None:
    """Compares the letters that can follow after `text`."""
    node = trie_of(WORDS)._find_node(text)
    result = None if node is None else sorted(node.children)
    check_equal(f"the children of _find_node({text!r}) with the words {WORDS}", result, expected)


def test_some_letters():
    check("te", ["a", "n"])
    check("t", ["e", "o"])


def test_the_end_of_a_word():
    check("ten", [])


def test_no_letters_lead_to_the_root():
    check("", ["i", "t"])


def test_no_such_node():
    check("tx", None)
    check("x", None)


def test_too_many_letters():
    check("tent", None)


def test_nothing_is_created():
    trie = trie_of(["to"])
    trie._find_node("tea")
    check_equal("the nodes after _find_node('tea')", describe(trie._root), ["t", "to*"])
