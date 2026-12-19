COUNT_DOWN = [
    ("load", 0),
    ("jump_if_zero", 6),
    ("print", 0),
    ("subtract", 1),
    ("store", 0),
    ("jump", 1),
    ("stop", 0),
]


def test_count_down():
    c = computer_with([4, 1])
    check_equal("run(count_down)", c.run(COUNT_DOWN), True)
    check_equal("the output", c.output, [4, 3, 2, 1])


def test_an_endless_loop():
    c = computer_with([0])
    check_equal("run of an endless loop", c.run([("set", 1), ("jump", 0)]), False)


def test_the_limit():
    program = [("set", 1), ("print", 0), ("stop", 0)]
    check_equal("run of 3 instructions with the limit 3", computer_with([]).run(program, 3), True)
    check_equal("run of 3 instructions with the limit 2", computer_with([]).run(program, 2), False)
