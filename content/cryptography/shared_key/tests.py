def test_both_get_the_same_key():
    for a, b in ((6, 15), (123456, 654321), (99999999, 1)):
        alice = shared_key(public_number(b), a)
        bob = shared_key(public_number(a), b)
        check_equal(f"Alice's key for the secrets {a} and {b}, compared to Bob's", alice, bob)


def test_the_value():
    check_equal("shared_key(public_number(3), 2)", shared_key(public_number(3), 2), 7**6)
    check_equal("shared_key(public_number(654321), 123456)", shared_key(public_number(654321), 123456), 1328560214)
