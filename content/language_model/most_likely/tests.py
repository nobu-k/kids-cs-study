def test_one_is_the_most_frequent():
    check_equal("most_likely({'river': 1, 'fox': 2})", most_likely({"river": 1, "fox": 2}), "fox")


def test_the_same_count():
    check_equal("most_likely({'owl': 3, 'bear': 3, 'fox': 1})", most_likely({"owl": 3, "bear": 3, "fox": 1}), "bear")


def test_write_a_text():
    counts = count_followers(STORY)
    text = ["in"]
    while len(text) < 16:
        text.append(most_likely(counts[text[-1]]))
    print("      " + " ".join(text))
    check_equal("the first words", text[:5], ["in", "the", "fox", "likes", "the"])
