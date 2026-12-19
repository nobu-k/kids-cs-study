def test_the_example():
    check_equal("guess_shift('wkh wuhh qhduhvw wkh eulgjh')", guess_shift("wkh wuhh qhduhvw wkh eulgjh"), 3)


def test_every_shift():
    text = "we meet at the old bridge when the sun sets, then we leave together"
    for shift in range(26):
        secret = shift_text(text, shift)
        check_equal(f"guess_shift({secret!r})", guess_shift(secret), shift)


def test_read_the_message():
    secret = "aopz tlzzhnl pz zljyla, huk uvivkf zovbsk ilhisl av ylhk pa"
    plain = shift_text(secret, 26 - guess_shift(secret))
    check_equal("the decrypted message", plain, "this message is secret, and nobody should beable to read it")
