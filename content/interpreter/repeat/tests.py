def check(count: str, body: str, expected: list[int], **variables: int) -> None:
    state = state_with(**variables)
    run_block(repeat(parse_one(count), parse(body)), state)
    check_equal(f"the output of: repeat {count} {{ {body} }}", state.output, expected)


def test_three_times():
    check("3", "print 7", [7, 7, 7])


def test_the_count_is_an_expression():
    check("x * 2", "print x", [2, 2, 2, 2], x=2)


def test_zero_times():
    check("0", "print 7", [])


def test_the_body_changes_variables():
    check("5", "a = a * 2  print a", [2, 4, 8, 16, 32], a=1)
