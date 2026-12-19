def test_print():
    check_equal("run('print 3 + 4')", run("print 3 + 4"), [7])


def test_variables():
    check_equal("run('x = 3  print x  print x * x')", run("x = 3  print x  print x * x"), [3, 9])


def test_change_a_variable():
    check_equal("run('x = 3  x = x + 1  print x')", run("x = 3  x = x + 1  print x"), [4])


def test_swap_two_variables():
    text = "a = 1  b = 2  old = a  a = b  b = old  print a  print b"
    check_equal(f"run({text!r})", run(text), [2, 1])
