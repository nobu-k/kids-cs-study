def test_the_example():
    log = [("set", 1, "Ana", 50), ("set", 2, "Cem", 7), ("set", 1, "Ben", 70), ("commit", 1), ("set", 2, "Ana", 0)]
    check_equal(f"recover({log})", recover(log), {"Ana": 50, "Ben": 70})


def test_the_last_change_wins():
    log = [("set", 1, "Ana", 50), ("commit", 1), ("set", 2, "Ana", 60), ("commit", 2)]
    check_equal(f"recover({log})", recover(log), {"Ana": 60})


def test_nothing_is_complete():
    log = [("set", 1, "Ana", 50), ("set", 1, "Ben", 70)]
    check_equal(f"recover({log})", recover(log), {})


def test_an_empty_log():
    check_equal("recover([])", recover([]), {})
