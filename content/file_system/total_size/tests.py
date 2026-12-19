def check(folders: dict[str, list[str]], sizes: dict[str, int], name: str, expected: int) -> None:
    what = f"total_size({folders}, {sizes}, {name!r})"
    check_equal(what, total_size(folders, sizes, name), expected)


def test_three_levels():
    check(
        {"home": ["notes.txt", "photos"], "old": ["dog.png"], "photos": ["cat.png", "old"]},
        {"cat.png": 4000, "dog.png": 1100, "notes.txt": 20},
        "home",
        5120,
    )


def test_a_single_file():
    check({}, {"cat.png": 4000}, "cat.png", 4000)


def test_an_empty_folder():
    check({"new": []}, {}, "new", 0)
