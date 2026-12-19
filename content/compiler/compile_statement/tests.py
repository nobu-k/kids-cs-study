def test_the_code_for_set():
    expected = [("load", "y"), ("push", 1), ("calculate", "+"), ("store", "x")]
    check_equal("the code for x = y + 1", compile_block(parse("x = y + 1")), expected)


def test_the_code_for_print():
    expected = [("load", "x"), ("print",)]
    check_equal("the code for print x", compile_block(parse("print x")), expected)


def test_run_a_program():
    check_output(compile_block, "x = 3 + 4  print x  x = x * 2  print x", [7, 14])


def test_swap_two_variables():
    check_output(compile_block, "old = a  a = b  b = old  print a  print b", [2, 1], a=1, b=2)
