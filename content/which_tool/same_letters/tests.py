def check(all_words: str, groups: list[str]) -> None:
    words = all_words.split()
    expected = [group.split() for group in groups]
    check_equal(f"same_letters({words})", same_letters(words), expected)


def test_the_example():
    check("listen act silent dog cat enlist", ["listen silent enlist", "act cat", "dog"])


def test_no_words():
    check("", [])


def test_all_words_are_different():
    check("one two three", ["one", "two", "three"])


def test_the_same_word_twice():
    check("tea eat tea", ["tea eat tea"])


def test_repeated_letters_count():
    check("aab abb bab aba", ["aab aba", "abb bab"])


def test_thousands_of_words():
    letters = "abcdefghij"
    words = ["".join(letters[int(digit)] for digit in str(number)) for number in scrambled(15000)]
    check_fast("same_letters with 15000 words", lambda: same_letters(words))
    groups = same_letters(words)
    check_equal("the number of groups of 15000 words", len(groups), 1642)
