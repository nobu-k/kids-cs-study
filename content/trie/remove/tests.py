def check(words: list[str], removed: str, expected_result: bool, expected_nodes: list[str]) -> None:
    what = f"remove({removed!r}) with the words {words}"
    trie = trie_of(words)
    check_equal(what, trie.remove(removed), expected_result)
    check_equal(f"the nodes after {what}", describe(trie._root), expected_nodes)


def test_the_example():
    check(["in", "tea", "to"], "tea", True, ["i", "in*", "t", "to*"])


def test_another_word_needs_the_nodes():
    check(["tea", "team"], "tea", True, ["t", "te", "tea", "team*"])


def test_a_word_on_the_way_stays():
    check(["tea", "teamwork"], "teamwork", True, ["t", "te", "tea*"])


def test_the_only_word():
    check(["to"], "to", True, [])


def test_a_word_that_is_not_there():
    check(["tea"], "ten", False, ["t", "te", "tea*"])
    check(["tea"], "teas", False, ["t", "te", "tea*"])


def test_only_the_beginning_of_a_word():
    check(["tea"], "te", False, ["t", "te", "tea*"])
