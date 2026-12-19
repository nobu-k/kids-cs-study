FLIP = {("a", "0"): ("1", 1, "a"), ("a", "1"): ("0", 1, "a")}


def test_one_step():
    machine = Machine("a", "101")
    check_equal("step(machine, rules)", step(machine, FLIP), True)
    check_equal("the tape", machine.tape, {0: "0", 1: "0", 2: "1"})
    check_equal("the position", machine.position, 1)


def test_until_it_stops():
    machine = Machine("a", "101")
    for _ in range(3):
        step(machine, FLIP)
    check_equal("step(machine, rules) at the end", step(machine, FLIP), False)
    check_equal("the tape", "".join(machine.tape[i] for i in range(3)), "010")


def test_to_the_left_of_the_text():
    machine = Machine("a", "1")
    rules = {("a", "1"): ("1", -1, "b"), ("b", "_"): ("7", 1, "c")}
    step(machine, rules)
    check_equal("the state", machine.state, "b")
    check_equal("the position", machine.position, -1)
    check_equal("step(machine, rules) on an empty cell", step(machine, rules), True)
    check_equal("the tape", machine.tape, {0: "1", -1: "7"})
