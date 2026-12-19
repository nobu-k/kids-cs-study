def check(arrives: list[bool], expected: int) -> None:
    events = iter(arrives)
    used = []

    def wire() -> bool:
        used.append(next(events, None))
        if used[-1] is None:
            raise RuntimeError("the wire was used too often")
        return used[-1]

    check_equal(f"count_sends(wire), and what arrives is {arrives}", count_sends(wire), expected)
    check_equal("how often the wire was used", len(used), len(arrives))


def test_everything_arrives():
    check([True, True], 1)


def test_the_packet_is_lost():
    check([False, True, True], 2)
    check([False, False, False, True, True], 4)


def test_the_confirmation_is_lost():
    check([True, False, True, True], 2)


def test_bad_luck():
    check([False, True, False, False, True, False, True, True], 5)
