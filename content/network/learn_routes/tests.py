def test_a_new_destination():
    known = {"A": 0, "B": 4}
    check_equal("learn_routes(known, heard, 4)", learn_routes(known, {"B": 0, "C": 1, "A": 4}, 4), True)
    check_equal("the distances after that", known, {"A": 0, "B": 4, "C": 5})


def test_a_shorter_way():
    known = {"A": 0, "B": 4, "C": 5, "D": 1}
    check_equal("learn_routes(known, heard, 1)", learn_routes(known, {"D": 0, "C": 2, "B": 3}, 1), True)
    check_equal("the distances after that", known, {"A": 0, "B": 4, "C": 3, "D": 1})


def test_nothing_new():
    known = {"A": 0, "B": 4}
    check_equal("learn_routes(known, heard, 4)", learn_routes(known, {"B": 0, "A": 4}, 4), False)
    check_equal("the distances after that", known, {"A": 0, "B": 4})


def test_a_whole_network():
    wires = [("A", "B", 4), ("A", "C", 1), ("C", "B", 2), ("B", "D", 5), ("C", "D", 9)]
    routers = {name: {name: 0} for name in "ABCD"}
    changed, rounds = True, 0
    while changed and rounds < 20:
        changed, rounds = False, rounds + 1
        for one, other, cost in wires:
            changed |= learn_routes(routers[one], routers[other], cost)
            changed |= learn_routes(routers[other], routers[one], cost)
    check_equal("what router A knows at the end", routers["A"], {"A": 0, "B": 3, "C": 1, "D": 8})
