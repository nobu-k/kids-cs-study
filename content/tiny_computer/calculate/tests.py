def test_add():
    c = computer_with([5, 6], value=10)
    c.calculate("add", 1)
    check_equal("the register: 10 after add 1", c.value, 16)
    check_equal("the memory", c.memory, [5, 6])


def test_subtract():
    c = computer_with([5, 6], value=2)
    c.calculate("subtract", 0)
    check_equal("the register: 2 after subtract 0", c.value, -3)


def test_another_instruction():
    c = computer_with([5, 6], value=2)
    c.calculate("load", 0)
    check_equal("the register: 2 after load 0", c.value, 2)
