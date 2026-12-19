def test_the_table_is_complete():
    expected = [(state, digit) for state in "012" for digit in "01"]
    check_equal("the sorted keys of the table", sorted(divisible_table() or {}), expected)


def test_small_numbers():
    table = divisible_table()
    for number in range(20):
        result = accepts(table, "0", ["0"], f"{number:b}")
        check_equal(f"the answer for {number}, in binary {number:b}", result, number % 3 == 0)


def test_a_huge_number():
    number = 3**500
    table = divisible_table()
    check_equal("the answer for 3 to the power of 500", accepts(table, "0", ["0"], f"{number:b}"), True)
    check_equal("the answer for the next number", accepts(table, "0", ["0"], f"{number + 1:b}"), False)
