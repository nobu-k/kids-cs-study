def test_three_words():
    steps = steps_to(index_of(["cat", "cot", "dot"]), "dot")
    check_equal('steps_to(index, "dot")', steps, {"dot": 0, "cot": 1, "cat": 2})


def test_words_that_cannot_reach_the_goal():
    steps = steps_to(index_of(["cat", "cot", "pig"]), "cat")
    check_equal('steps_to(index, "cat")', steps, {"cat": 0, "cot": 1})


def test_the_fewest_steps_count():
    # There is a long and a short way from "cat" to "dog".
    words = ["cat", "bat", "bag", "bog", "cot", "cog", "dog"]
    steps = steps_to(index_of(words), "dog")
    check_equal('the steps from "cat" to "dog"', steps["cat"], 3)


def test_many_words():
    steps = steps_to(index_of(WORDS), "warm")
    for word, expected in [("warm", 0), ("ward", 1), ("card", 2), ("cord", 3), ("cold", 4)]:
        check_equal(f'the steps from "{word}" to "warm"', steps[word], expected)
    check_equal("the number of words found", len(steps), len(WORDS) - 1)
