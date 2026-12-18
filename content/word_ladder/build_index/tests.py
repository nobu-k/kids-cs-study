def test_one_word():
    check_equal('build_index(["no"])', build_index(["no"]), {"_o": ["no"], "n_": ["no"]})


def test_words_share_a_drawer():
    index = build_index(["cat", "dog", "cot", "cut"])
    check_equal('index["c_t"]', index["c_t"], ["cat", "cot", "cut"])
    check_equal('index["_at"]', index["_at"], ["cat"])
    check_equal("the number of drawers", len(index), 10)


def test_no_words():
    check_equal("build_index([])", build_index([]), {})


def test_many_words():
    check_equal("the index of many words", build_index(WORDS), index_of(WORDS))
