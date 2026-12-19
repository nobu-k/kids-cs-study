WORDS = ["in", "plan", "plane", "planet", "plant", "tan", "tea", "ten", "to"]


def check(word: str, words: list[str], limit: int, expected: list[tuple[int, str]]) -> None:
    what = f"similar_words({word!r}, trie of {words}, {limit})"
    check_equal(what, similar_words(word, make_trie(words), limit), expected)


def test_the_word_itself():
    check("ten", WORDS, 0, [(0, "ten")])


def test_one_change():
    check("tan", WORDS, 1, [(0, "tan"), (1, "ten")])
    check("plann", WORDS, 1, [(1, "plan"), (1, "plane"), (1, "plant")])


def test_two_changes():
    check("plann", WORDS, 2, [(1, "plan"), (1, "plane"), (2, "planet"), (1, "plant")])
    check("ton", ["in", "up", "ten"], 2, [(2, "in"), (1, "ten")])


def test_nothing_is_similar():
    check("giraffe", WORDS, 2, [])


def test_an_empty_trie():
    check("ten", [], 2, [])


def test_branches_are_skipped():
    class Closed(Node):
        @property
        def children(self) -> None:
            raise AssertionError("the nodes below xy were visited, although the limit is exceeded")

        @children.setter
        def children(self, value: dict[str, Node]) -> None:
            pass

    root = make_trie(["ten", "xy"])
    root.children["x"].children["y"] = Closed()
    check_equal("similar_words('ten', trie, 1)", similar_words("ten", root, 1), [(0, "ten")])
