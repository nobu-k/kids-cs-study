def check(text: str, first: str, second: str, expected: str) -> None:
    result = merge_pair(text.split(), first, second)
    check_equal(f"merge_pair({text.split()}, {first!r}, {second!r})", result, expected.split())


def test_the_example():
    check("l o w _ l o w e r", "l", "o", "lo w _ lo w e r")
    check("lo w _ lo w e r", "lo", "w", "low _ low e r")


def test_three_equal_parts():
    check("a a a b", "a", "a", "aa a b")


def test_at_the_end():
    check("x y l", "l", "o", "x y l")
    check("x l o", "l", "o", "x lo")


def test_tokens_of_the_story():
    parts = list("_".join(STORY))
    for _ in range(25):
        pairs = list(zip(parts, parts[1:]))
        parts = merge_pair(parts, *max(sorted(set(pairs)), key=pairs.count))
    tokens = sorted(set(parts), key=lambda token: (-len(token), token))
    print("      the longest tokens: " + "  ".join(tokens[:12]))
    check_equal("Did it find the token the_?", any("the_" in token for token in tokens), True)
    check_equal("Is the text still the same?", "".join(parts) == "_".join(STORY), True)
