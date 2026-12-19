def test_some_codes():
    check_equal("decode(307)", decode(307), ("store", 7))
    check_equal("decode(0)", decode(0), ("stop", 0))
    check_equal("decode(899)", decode(899), ("jump_if_zero", 99))


def test_every_instruction():
    for name in NAMES:
        for number in (0, 5, 42):
            check_equal(f"decode({encode(name, number)})", decode(encode(name, number)), (name, number))


def test_a_program_from_numbers():
    # The numbers are a program that adds memory[0] and memory[1].
    c = computer_with([30, 12])
    c.run([decode(code) for code in [200, 501, 400, 0]])
    check_equal("the output of the program 200, 501, 400, 0", c.output, [42])
