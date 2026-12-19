def check(words: list[str], expected: tuple[list[str], str | None, str | None]) -> None:
    check_equal(f"redirect({words})", redirect(words), expected)


def test_both():
    check(["sort", "<", "names.txt", ">", "sorted.txt"], (["sort"], "names.txt", "sorted.txt"))


def test_only_the_output():
    check(["list", "-l", ">", "files.txt"], (["list", "-l"], None, "files.txt"))


def test_nothing():
    check(["list", "-l"], (["list", "-l"], None, None))


def test_in_the_middle_of_the_command():
    check(["sort", ">", "out", "-r"], (["sort", "-r"], None, "out"))
