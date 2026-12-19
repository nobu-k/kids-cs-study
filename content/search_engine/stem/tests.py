def check(word: str, expected: str) -> None:
    check_equal(f"stem({word!r})", stem(word), expected)


def test_three_forms_of_one_word():
    check("hunting", "hunt")
    check("hunted", "hunt")
    check("hunts", "hunt")
    check("hunt", "hunt")


def test_too_short():
    check("sing", "sing")
    check("red", "red")
    check("is", "is")


def test_the_longest_ending_that_fits():
    check("boxes", "box")
    check("uses", "use")


def test_no_ending():
    check("whale", "whale")
