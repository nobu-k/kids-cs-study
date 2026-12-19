def check(packets: list[tuple[int, str]], count: int, expected: str | None) -> None:
    check_equal(f"join_packets({packets}, {count})", join_packets(packets, count), expected)


def test_in_order():
    check([(0, "Hello"), (1, ", wor"), (2, "ld!")], 3, "Hello, world!")


def test_another_order():
    check([(2, "ld!"), (0, "Hello"), (1, ", wor")], 3, "Hello, world!")


def test_twice():
    check([(1, "b"), (0, "a"), (1, "b"), (0, "a")], 2, "ab")


def test_a_packet_is_missing():
    check([(2, "ld!"), (0, "Hello")], 3, None)
    check([(0, "Hello"), (1, ", wor")], 3, None)
    check([(0, "a"), (0, "a"), (0, "a")], 3, None)
