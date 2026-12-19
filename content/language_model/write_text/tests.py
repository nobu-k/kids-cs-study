def test_some_stories():
    counts = count_followers(STORY)
    for seed in range(1, 6):
        print("      " + write_text(counts, "the", random_numbers(14, 1000000, seed)))
    words = write_text(counts, "the", random_numbers(14, 1000000)).split()
    check_equal("the number of words", len(words), 15)


def test_a_small_model():
    counts = {"a": {"b": 1, "c": 3}, "b": {"a": 1}, "c": {"b": 2}}
    check_equal("write_text(counts, 'a', [0, 0, 1, 1, 7])", write_text(counts, "a", [0, 0, 1, 1, 7]), "a b a c b a")


def test_large_numbers():
    counts = {"a": {"b": 1, "a": 3}, "b": {"a": 5}}
    check_equal("write_text(counts, 'a', [4, 7, 100])", write_text(counts, "a", [4, 7, 100]), "a a b a")


def test_no_new_words():
    check_equal("write_text(counts, 'a', [])", write_text({"a": {"a": 1}}, "a", []), "a")
