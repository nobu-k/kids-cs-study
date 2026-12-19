def check(text: str, shift: int, expected: str) -> None:
    check_equal(f"shift_text({text!r}, {shift})", shift_text(text, shift), expected)


def test_caesar():
    check("attack at dawn", 3, "dwwdfn dw gdzq")


def test_after_z_comes_a():
    check("xyz", 1, "yza")
    check("xyz", 25, "wxy")


def test_other_characters():
    check("no, 3 times!", 1, "op, 3 ujnft!")


def test_there_and_back():
    secret = shift_text("a secret message", 11)
    check_equal("shift_text(secret, 26 - 11)", shift_text(secret, 26 - 11), "a secret message")
