def test_the_code():
    expected = [
        ("load", "x"),
        ("skip_if_zero", 5),
        ("load", "x"),
        ("push", 1),
        ("calculate", "-"),
        ("store", "x"),
        ("skip", -7),
    ]
    check_equal("the code for while x { x = x - 1 }", compile_block(parse("while x { x = x - 1 }")), expected)


def test_count_down():
    check_output(compile_block, "while x > 0 { print x  x = x - 1 }  print 99", [3, 2, 1, 99], x=3)


def test_the_body_never_runs():
    check_output(compile_block, "while x > 0 { print x  x = x - 1 }  print 99", [99], x=0)


def test_greatest_common_divisor():
    check_output(compile_block, "while b > 0 { rest = a % b  a = b  b = rest }  print a", [6], a=48, b=18)


def test_a_loop_in_a_loop():
    text = "a = 1  while a < 4 { b = 1  while b < a + 1 { print a * b  b = b + 1 }  a = a + 1 }"
    check_output(compile_block, text, [1, 2, 4, 3, 6, 9])
