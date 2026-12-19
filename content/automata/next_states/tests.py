TABLE = {("a", "0"): ["a", "b"], ("a", "1"): ["a"], ("b", "1"): ["c"]}


def check(states: set[str], character: str, expected: set[str]) -> None:
    result = next_states(TABLE, states, character)
    check_equal(f"next_states(TABLE, {sorted(states)}, {character!r})", result, expected)


def test_one_state():
    check({"a"}, "0", {"a", "b"})
    check({"a"}, "1", {"a"})


def test_several_states():
    check({"a", "b"}, "1", {"a", "c"})


def test_a_dead_end():
    check({"c"}, "1", set())
    check({"a", "c"}, "0", {"a", "b"})


def test_whole_texts():
    for text, expected in (("1101", True), ("01", True), ("010", False), ("", False)):
        result = accepts_any(TABLE, "a", "c", text)
        check_equal(f"accepts_any(TABLE, 'a', 'c', {text!r})", result, expected)
