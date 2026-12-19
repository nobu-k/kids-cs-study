def test_a_loop():
    lines = ["again:", "load 0", "jump_if_zero end", "subtract 3", "jump again", "end:", "stop"]
    check_equal("find_labels(lines)", find_labels(lines), {"again": 0, "end": 4})


def test_no_labels():
    check_equal("find_labels(['stop'])", find_labels(["stop"]), {})


def test_two_labels_at_the_same_place():
    lines = ["set 1", "first:", "second:", "stop"]
    check_equal("find_labels(lines)", find_labels(lines), {"first": 1, "second": 1})
