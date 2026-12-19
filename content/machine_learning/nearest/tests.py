def test_a_map_of_all_answers():
    examples = clouds(5)
    show_map("The color of each place is the answer for it", examples, lambda x, y: nearest(examples, x, y))
    check_equal("the answer for the place of a red example", nearest(examples, examples[0].x, examples[0].y), "r")


def test_the_example():
    examples = [Example(0, 0, "r"), Example(1, 1, "r"), Example(4, 1, "b")]
    check_equal("nearest(examples, 3, 1)", nearest(examples, 3, 1), "b")
    check_equal("nearest(examples, 0, 2)", nearest(examples, 0, 2), "r")


def test_a_diagonal():
    # The distance to the first one is 5, and to the second one 4.2.
    examples = [Example(5, 0, "r"), Example(3, 3, "b")]
    check_equal("nearest(examples, 0, 0)", nearest(examples, 0, 0), "b")
