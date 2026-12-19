def check(words: list[str]) -> None:
    check_equal(f"words() after inserting {words}", trie_of(words).words(), sorted(words))


def test_the_example():
    check(["in", "tea", "ten", "to"])


def test_the_order_of_inserting_does_not_matter():
    check(["to", "ten", "in", "tea"])


def test_a_word_inside_of_another_one():
    check(["team", "tea", "teamwork"])


def test_an_empty_trie():
    check([])


def test_many_words():
    check([a + b + c for a in "xbk" for b in "oea" for c in "tnd"])
