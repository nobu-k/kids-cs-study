def check(texts: list[list[str]], expected: dict[str, list[int]]) -> None:
    check_equal(f"build_index({texts})", build_index(texts), expected)


def test_three_texts():
    check(
        [
            ["the", "white", "whale"],
            ["the", "ship", "and", "the", "sea"],
            ["the", "whale", "and", "the", "ship"],
        ],
        {
            "the": [0, 1, 2],
            "white": [0],
            "whale": [0, 2],
            "ship": [1, 2],
            "and": [1, 2],
            "sea": [1],
        },
    )


def test_a_word_that_is_repeated():
    check([["no", "no", "no"], ["yes", "no"]], {"no": [0, 1], "yes": [1]})


def test_an_empty_text():
    check([[], ["a"]], {"a": [1]})


def test_no_texts():
    check([], {})
