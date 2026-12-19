def test_learned_and_new_examples():
    learned, new = clouds(10, 60, 56), clouds(99, 200, 56)
    results = {}
    for name, exam in (("learned", learned), ("new", new)):
        for k in (1, 15):
            answers = [vote(learned, one.x, one.y, k) for one in exam]
            results[name, k] = share_correct(answers, [one.label for one in exam]) or 0
            print(f"      {name} examples, {k} neighbors: {100 * results[name, k]:.0f} % correct")
    check_close("the share for learned examples and a single neighbor", results["learned", 1], 1)
    check_equal("Is it worse for new examples?", results["new", 1] < 0.95, True)


def test_three_of_four():
    check_close("share_correct(['r', 'b', 'b', 'r'], ['r', 'b', 'r', 'r'])", share_correct(["r", "b", "b", "r"], ["r", "b", "r", "r"]), 0.75)


def test_all_or_nothing():
    check_close("share_correct(['r', 'b'], ['r', 'b'])", share_correct(["r", "b"], ["r", "b"]), 1)
    check_close("share_correct(['r', 'b'], ['b', 'r'])", share_correct(["r", "b"], ["b", "r"]), 0)
