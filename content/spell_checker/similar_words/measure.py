def make_words(count: int) -> list[str]:
    """Returns words of six letters. Each of them consists of the letters a to j."""
    digits_to_letters = str.maketrans("0123456789", "abcdefghij")
    return [f"{number:06}".translate(digits_to_letters) for number in random_numbers(count)]


def with_trie(count: int) -> float:
    root = make_trie(make_words(count))
    return time_of(lambda: similar_words("abcdef", root, 1))


def with_list(count: int) -> float:
    words = make_words(count)

    def distance(a: str, b: str) -> int:
        row = list(range(len(b) + 1))
        for letter in a:
            row = next_row(row, letter, b)
        return row[-1]

    return time_of(lambda: [word for word in words if distance(word, "abcdef") <= 1])


def measure_all() -> None:
    cases = {"trie": with_trie, "every word": with_list}
    measure("Finding similar words in a dictionary with n words", "n", [500, 1000, 2000, 4000, 6000], cases)
