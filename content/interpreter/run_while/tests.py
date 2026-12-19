def test_count_down():
    text = "x = 3  while x > 0 { print x  x = x - 1 }"
    check_equal(f"run({text!r})", run(text), [3, 2, 1])


def test_the_body_never_runs():
    text = "while 1 > 2 { print 1 }  print 2"
    check_equal(f"run({text!r})", run(text), [2])


def test_a_loop_in_a_loop():
    text = "a = 1  while a < 4 { b = 1  while b < a + 1 { print a * b  b = b + 1 }  a = a + 1 }"
    check_equal(f"run({text!r})", run(text), [1, 2, 4, 3, 6, 9])
