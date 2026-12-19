def check(word: str, expected: list[str]) -> None:
    # The order does not matter, so the test sorts the result.
    result = sorted(neighbors(index_of(WORDS), word))
    check_equal(f'neighbors(index, "{word}"), sorted by the test', result, expected)


def test_several_neighbors():
    check("cold", ["bold", "cord", "gold"])
    check("cord", ["card", "cold", "core", "corn", "word"])


def test_no_neighbors():
    check("echo", [])


def test_a_word_that_is_not_in_the_list():
    check("told", ["bold", "cold", "gold"])
    check("zzzz", [])
