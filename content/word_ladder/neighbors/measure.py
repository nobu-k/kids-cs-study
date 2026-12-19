def make_words(count: int) -> list[str]:
    """Returns words of five letters. Each of them consists of the letters a to j."""
    digits_to_letters = str.maketrans("0123456789", "abcdefghij")
    return [f"{number % 100000:05}".translate(digits_to_letters) for number in random_numbers(count)]


def with_index(count: int) -> float:
    words = make_words(count)
    index = build_index(words)
    return time_of(lambda: [neighbors(index, word) for word in words[:20]])


def with_every_word(count: int) -> float:
    words = make_words(count)
    return time_of(
        lambda: [[other for other in words if is_one_step(word, other)] for word in words[:20]]
    )


def measure_all() -> None:
    cases = {"index": with_index, "compare with every word": with_every_word}
    measure("The neighbors of 20 words in a list of n words", "n", [100, 250, 500, 1000, 1500], cases)
