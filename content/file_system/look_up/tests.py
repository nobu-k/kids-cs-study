def check(folders: dict[int, dict[str, int]], path: str, expected: int | None) -> None:
    check_equal(f"look_up({folders}, {path!r})", look_up(folders, path), expected)


def test_a_file():
    check({0: {"etc": 2, "home": 4}, 4: {"notes.txt": 9, "photos": 6}}, "/home/notes.txt", 9)


def test_a_folder():
    check({0: {"etc": 2, "home": 4}, 4: {"notes.txt": 9, "photos": 6}}, "/home", 4)


def test_the_root():
    check({0: {}}, "/", 0)


def test_it_does_not_exist():
    check({0: {"home": 4}, 4: {}}, "/home/cat.png", None)
    check({0: {"home": 4}, 4: {}}, "/work/cat.png", None)


def test_a_file_is_no_folder():
    check({0: {"notes.txt": 9}}, "/notes.txt/more", None)
