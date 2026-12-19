def test_three_maps():
    examples = clouds(5)
    for k in (1, 5, 15):
        show_map(f"The {k} nearest neighbors vote", examples, lambda x, y: vote(examples, x, y, k))
    check_equal("the answer at the top left with k = 5", vote(examples, 2, 2, 5), "r")


def test_one_against_two():
    examples = [Example(0, 0, "r"), Example(2, 0, "b"), Example(0, 3, "b"), Example(50, 50, "r")]
    check_equal("vote(examples, 0, 0, 1)", vote(examples, 0, 0, 1), "r")
    check_equal("vote(examples, 0, 0, 3)", vote(examples, 0, 0, 3), "b")


def test_all_examples():
    examples = [Example(0, 0, "r"), Example(9, 9, "b"), Example(8, 8, "b"), Example(7, 7, "b"), Example(1, 1, "r")]
    check_equal("vote(examples, 0, 0, 5)", vote(examples, 0, 0, 5), "b")
