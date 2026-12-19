PROGRAM = [("load", 0), ("add", 1), ("store", 2), ("jump", 5), ("set", 0), ("stop", 0)]


def test_one_step():
    c = computer_with([3, 4, 0])
    check_equal("step(program) for load 0", c.step(PROGRAM), True)
    check_equal("the register", c.value, 3)
    check_equal("the position", c.position, 1)


def test_four_steps():
    c = computer_with([3, 4, 0])
    for _ in range(4):
        c.step(PROGRAM)
    check_equal("the memory after 3 + 4", c.memory, [3, 4, 7])
    check_equal("the position after the jump", c.position, 5)


def test_stop():
    c = computer_with([3, 4, 0], position=5)
    check_equal("step(program) for stop", c.step(PROGRAM), False)
    check_equal("the position", c.position, 5)
