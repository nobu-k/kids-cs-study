def test_keep_the_old_value():
    check_equal("next_bits([1, 0, 1], [0, 1, 1], 0)", next_bits([1, 0, 1], [0, 1, 1], 0), [1, 0, 1])


def test_store_the_new_value():
    check_equal("next_bits([1, 0, 1], [0, 1, 1], 1)", next_bits([1, 0, 1], [0, 1, 1], 1), [0, 1, 1])


def test_a_counter():
    # The register always gets its own value plus 1.
    stored = to_bits(0, 4)
    for _ in range(20):
        lamps = "".join(".#"[bit] for bit in reversed(stored))
        show_picture(f"The register counts: {to_number(stored)}", [lamps])
        stored = next_bits(stored, add_numbers(stored, to_bits(1, 4)), 1)
    check_equal("the register after 20 rounds", stored, to_bits(4, 4))
