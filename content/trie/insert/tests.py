def check(words: list[str], expected: list[str]) -> None:
    trie = Trie()
    for word in words:
        trie.insert(word)
    check_equal(f"the nodes after inserting {words}", describe(trie._root), expected)


def test_one_word():
    check(["to"], ["t", "to*"])


def test_words_with_the_same_beginning():
    check(["tea", "ten"], ["t", "te", "tea*", "ten*"])


def test_the_example():
    check(["in", "tea", "ten", "to"], ["i", "in*", "t", "te", "tea*", "ten*", "to*"])


def test_a_word_that_begins_with_another_one():
    check(["tea", "team"], ["t", "te", "tea*", "team*"])


def test_a_word_that_is_the_beginning_of_another_one():
    check(["team", "tea"], ["t", "te", "tea*", "team*"])


def test_the_same_word_twice():
    check(["to", "to"], ["t", "to*"])
