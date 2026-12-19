PROGRAM = """
if x > 10 {
    print 1
} else {
    print 2
}
print 3
"""


def check(text: str, expected: list[int], **variables: int) -> None:
    state = state_with(**variables)
    run_block(parse(text), state)
    check_equal(f"the output with {variables}", state.output, expected)


def test_true():
    check(PROGRAM, [1, 3], x=11)


def test_false():
    check(PROGRAM, [2, 3], x=10)


def test_without_else():
    check("if x == 1 { print 7 }", [7], x=1)
    check("if x == 1 { print 7 }", [], x=2)


def test_an_if_in_an_if():
    text = "if x > 0 { if x > 9 { print 2 } else { print 1 } } else { print 0 }"
    check(text, [2], x=12)
    check(text, [1], x=5)
    check(text, [0], x=0)
