def check(text: str, codes: dict[str, str], expected: str) -> None:
    check_equal(f"encode({text!r}, {codes})", encode(text, codes), expected)


def test_the_example():
    check("abracadabra", SAMPLE_CODES, "01101110100010101101110")


def test_one_letter():
    check("d", SAMPLE_CODES, "101")


def test_other_codes():
    check("xyx", {"x": "1", "y": "0"}, "101")


def test_an_empty_text():
    check("", SAMPLE_CODES, "")
