def check(word: str, words: list[str], expected: list[str]) -> None:
    """`words` begins with the most common word."""
    ranks = {word: rank for rank, word in enumerate(words)}
    what = f"suggest({word!r}) with the words {words}, the most common one first"
    check_equal(what, suggest(word, make_trie(words), ranks), expected)


def test_a_single_suggestion():
    check("hose", ["the", "house", "garden"], ["house"])


def test_the_distance_comes_first():
    check("hous", ["hour", "horse", "house"], ["hour", "house", "horse"])
    check("plannt", ["plan", "plants", "plant"], ["plant", "plan", "plants"])


def test_common_words_come_first():
    check("yuo", ["you", "your", "duo"], ["duo", "you", "your"])
    check("tan", ["ten", "can", "tin"], ["ten", "can", "tin"])
    check("tan", ["tin", "can", "ten"], ["tin", "can", "ten"])


def test_at_most_three():
    check("bat", ["cat", "hat", "rat", "mat"], ["cat", "hat", "rat"])


def test_nothing_is_similar():
    check("giraffe", ["the", "house"], [])
