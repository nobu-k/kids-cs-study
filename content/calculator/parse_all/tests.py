def test_whole_expressions():
    check_parse(parse_all, "2 + 3 * 4", "(2 + (3 * 4))")
    check_parse(parse_all, "x", "x")


def check_mistake(text: str) -> None:
    words = text.split()
    check_raises(f"parse_all({words})", ValueError, lambda: parse_all(words))


def test_words_that_are_left():
    check_mistake("2 + 3 4")
    check_mistake("( 1 + 2 ) )")
    check_mistake("x y")


def test_other_mistakes():
    check_mistake("2 +")
    check_mistake("")
