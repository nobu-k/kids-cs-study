def test_set():
    c = computer_with([5, 6])
    c.move_data("set", 7)
    check_equal("the register after set 7", c.value, 7)


def test_load():
    c = computer_with([5, 6])
    c.move_data("load", 1)
    check_equal("the register after load 1", c.value, 6)


def test_store():
    c = computer_with([5, 6], value=9)
    c.move_data("store", 0)
    check_equal("the memory after store 0", c.memory, [9, 6])


def test_print():
    c = computer_with([5, 6], value=9)
    c.move_data("print", 0)
    check_equal("the output after print", c.output, [9])


def test_another_instruction():
    c = computer_with([5, 6], value=9)
    c.move_data("add", 1)
    check_equal("the register after add 1", c.value, 9)
