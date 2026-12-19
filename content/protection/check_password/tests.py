def check(salt: str, secret: str, password: str, expected: bool) -> None:
    stored = (salt, digest(salt + secret))
    check_equal(f"check_password({stored}, {password!r})", check_password(stored, password), expected)


def test_the_right_password():
    check("x7f", "sesame", "sesame", True)
    check("q2k", "sesame", "sesame", True)


def test_wrong_passwords():
    check("x7f", "sesame", "Sesame", False)
    check("x7f", "sesame", "", False)


def test_the_salt_matters():
    stored = ("q2k", digest("x7f" + "sesame"))
    check_equal(f"check_password({stored}, 'sesame')", check_password(stored, "sesame"), False)
