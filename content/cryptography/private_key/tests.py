def test_the_example():
    check_equal("private_key(61, 53)", private_key(61, 53), 2753)


def test_other_primes():
    check_equal("private_key(11, 13)", private_key(11, 13), 113)
    check_equal("private_key(101, 113)", private_key(101, 113), 3953)


def test_encrypt_and_decrypt():
    n, d = 101 * 113, private_key(101, 113)
    for letter in "secret":
        encrypted = power_mod(ord(letter), E, n)
        decrypted = chr(power_mod(encrypted, d, n))
        check_equal(f"{letter!r}, encrypted to {encrypted} and decrypted again", decrypted, letter)
