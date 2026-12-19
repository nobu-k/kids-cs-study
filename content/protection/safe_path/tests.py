def check(path: str, expected: list[str] | None) -> None:
    check_equal(f"safe_path({path!r})", safe_path(path), expected)


def test_a_normal_path():
    check("photos/cat.png", ["photos", "cat.png"])


def test_out_of_the_folder():
    check("photos/../../../etc/passwords", None)


def test_up_and_down_again():
    check("photos/../texts/./a.txt", ["texts", "a.txt"])


def test_out_and_in_again():
    check("../server/cat.png", None)


def test_strange_but_harmless():
    check("//photos///cat.png", ["photos", "cat.png"])
    check("photos/..", [])
