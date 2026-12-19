def check(words: list[str], lines: list[str], expected: list[str]) -> None:
    check_equal(f"run_command({words}, {lines})", run_command(words, lines), expected)


def test_sort():
    check(["sort"], ["dog", "cat", "ant"], ["ant", "cat", "dog"])


def test_head():
    check(["head", "2"], ["dog", "cat", "ant"], ["dog", "cat"])
    check(["head", "9"], ["dog"], ["dog"])


def test_uniq_looks_only_at_neighbors():
    check(["uniq"], ["a", "a", "b", "b", "b", "a"], ["a", "b", "a"])


def test_grep():
    check(["grep", "ca"], ["cat", "dog", "scar"], ["cat", "scar"])


def test_no_lines():
    check(["sort"], [], [])
    check(["uniq"], [], [])
