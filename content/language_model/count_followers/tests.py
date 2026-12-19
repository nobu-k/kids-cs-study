def test_the_example():
    words = "the fox likes the river . the fox sleeps .".split()
    result = count_followers(words)
    check_equal("the followers of the", result["the"], {"fox": 2, "river": 1})
    check_equal("the followers of fox", result["fox"], {"likes": 1, "sleeps": 1})


def test_the_whole_result():
    check_equal("count_followers(['a', 'b', 'a', 'b'])", count_followers(["a", "b", "a", "b"]), {"a": {"b": 2}, "b": {"a": 1}})


def test_the_story():
    followers = count_followers(STORY)["the"]
    check_equal("how often fox follows the in the story", followers["fox"], 6)


def test_nothing_to_count():
    check_equal("count_followers(['a'])", count_followers(["a"]), {})
