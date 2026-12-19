COUNT_DOWN = ["again:", "load 0", "jump_if_zero end", "print", "subtract 1", "store 0", "jump again", "end:", "stop"]


def test_without_labels():
    check_equal("assemble(['set 7', 'print', 'stop'])", assemble(["set 7", "print", "stop"]), [("set", 7), ("print", 0), ("stop", 0)])


def test_with_labels():
    expected = [("load", 0), ("jump_if_zero", 6), ("print", 0), ("subtract", 1), ("store", 0), ("jump", 0), ("stop", 0)]
    check_equal("assemble(count_down)", assemble(COUNT_DOWN), expected)


def test_run_it():
    c = computer_with([5, 1])
    check_equal("the program stops", c.run(assemble(COUNT_DOWN)), True)
    check_equal("the output", c.output, [5, 4, 3, 2, 1])
