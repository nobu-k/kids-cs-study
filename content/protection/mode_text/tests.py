def check(mode: int, expected: str) -> None:
    check_equal(f"mode_text({mode})", mode_text(mode), expected)


def test_all_and_nothing():
    check(511, "rwxrwxrwx")
    check(0, "---------")


def test_a_program_of_a_group():
    check(488, "rwxr-x---")


def test_a_text_that_everybody_can_read():
    check(420, "rw-r--r--")


def test_only_one_bit():
    check(1, "--------x")
    check(256, "r--------")
