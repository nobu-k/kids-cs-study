def check(message: bytes, expected: int) -> None:
    check_equal(f"checksum({list(message)})", checksum(message), expected)


def test_a_small_sum():
    check(b"Hi!", 210)


def test_a_large_sum():
    check(bytes([200, 100]), 44)
    check(bytes([255] * 10), 246)


def test_an_empty_message():
    check(b"", 0)


def test_a_flipped_bit_is_found():
    message = b"The train leaves at 9:00"
    for bit in range(8):
        broken = bytes([message[0] ^ 1 << bit]) + message[1:]
        check_equal("is the checksum of the broken message different?", checksum(broken) != checksum(message), True)
