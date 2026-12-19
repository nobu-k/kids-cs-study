def make_words(count: int) -> list[str]:
    """Returns words of six letters. Each of them consists of the letters a to j."""
    digits_to_letters = str.maketrans("0123456789", "abcdefghij")
    return [f"{number:06}".translate(digits_to_letters) for number in random_numbers(count)]


def with_trie(count: int) -> float:
    trie = Trie()
    for word in make_words(count):
        trie.insert(word)
    beginnings = [word[:3] for word in make_words(50)]
    return time_of(lambda: [trie.complete(beginning) for beginning in beginnings])


def with_list(count: int) -> float:
    words = sorted(make_words(count))
    beginnings = [word[:3] for word in make_words(50)]

    def find(beginning: str) -> list[str]:
        return [word for word in words if word.startswith(beginning)]

    return time_of(lambda: [find(beginning) for beginning in beginnings])


def measure_all() -> None:
    cases = {"trie": with_trie, "list of all words": with_list}
    measure("Completing 50 beginnings with n words", "n", [1000, 2500, 5000, 7500, 10000], cases)
