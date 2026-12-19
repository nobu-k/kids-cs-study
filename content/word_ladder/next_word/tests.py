def check(words: list[str], goal: str, word: str, expected: str | None) -> None:
    index = index_of(words)
    steps = steps_to(index, goal)
    check_equal(f'next_word(index, steps to "{goal}", "{word}")', next_word(index, steps, word), expected)


def test_a_single_way():
    check(["cat", "cot", "dot"], "dot", "cat", "cot")
    check(["cat", "cot", "dot"], "dot", "cot", "dot")


def test_the_goal():
    check(["cat", "cot", "dot"], "dot", "dot", None)


def test_the_shorter_way():
    # From "cat", "bat" leads away from the goal.
    check(["bat", "cat", "cot", "cog", "dog"], "dog", "cat", "cot")


def test_many_words():
    index = index_of(WORDS)
    steps = steps_to(index, "warm")
    for word in steps:
        if word != "warm":
            result = next_word(index, steps, word)
            check_equal(f'the steps after next_word(index, steps, "{word}")', steps.get(result), steps[word] - 1)
