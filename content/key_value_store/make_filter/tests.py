def check(keys: list[str], size: int, expected: list[bool]) -> None:
    check_equal(f"make_filter({keys}, {size})", make_filter(keys, size), expected)


def test_one_key():
    check(["ant"], 10, [True, True, False, False, True, False, False, False, False, False])


def test_two_keys():
    check(
        ["ant", "bee"],
        16,
        [
            True,
            True,
            False,
            False,
            False,
            False,
            True,
            False,
            False,
            False,
            True,
            True,
            False,
            False,
            False,
            False,
        ],
    )


def test_no_keys():
    check([], 4, [False, False, False, False])


def test_the_same_key_twice():
    check(["cow", "cow"], 8, [False, False, True, False, True, False, False, True])
