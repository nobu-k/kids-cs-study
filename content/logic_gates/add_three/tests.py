def test_all_sums():
    for a in (0, 1):
        for b in (0, 1):
            for carry in (0, 1):
                total = a + b + carry
                check_equal(f"add_three({a}, {b}, {carry})", add_three(a, b, carry), (total % 2, total // 2))
