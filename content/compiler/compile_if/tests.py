def test_the_code():
    expected = [("load", "x"), ("skip_if_zero", 3), ("push", 1), ("print",), ("skip", 2), ("push", 2), ("print",)]
    code = compile_block(parse("if x { print 1 } else { print 2 }"))
    check_equal("the code for if x { print 1 } else { print 2 }", code, expected)


def test_run_it():
    text = "if x > 10 { print 1 } else { print 2 }  print 3"
    check_output(compile_block, text, [1, 3], x=11)
    check_output(compile_block, text, [2, 3], x=10)


def test_without_else():
    check_output(compile_block, "if x { print 1 }  print 2", [1, 2], x=1)
    check_output(compile_block, "if x { print 1 }  print 2", [2], x=0)


def test_an_if_in_an_if():
    text = "if x > 0 { if x > 9 { print 2 } else { print 1 } } else { print 0 }"
    check_output(compile_block, text, [2], x=12)
    check_output(compile_block, text, [1], x=5)
    check_output(compile_block, text, [0], x=0)
