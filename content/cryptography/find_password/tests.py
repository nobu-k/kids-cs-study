POPULAR = ["123456", "password", "qwerty", "dragon", "letmein", "football", "monkey"]


def check(password: str, expected: str | None) -> None:
    result = find_password(fingerprint(password), POPULAR)
    check_equal(f"find_password(the fingerprint of {password!r}, popular_words)", result, expected)


def test_a_popular_password():
    check("dragon", "dragon")
    check("123456", "123456")
    check("monkey", "monkey")


def test_a_good_password():
    check("correct horse battery staple", None)
    check("Dragon", None)
