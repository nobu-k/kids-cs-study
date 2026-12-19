def check(layers: list[dict[str, str | None]], path: str, expected: str | None) -> None:
    check_equal(f"read_file({layers}, {path!r})", read_file(layers, path), expected)


def test_the_top_layer_hides_the_others():
    check(
        [
            {"app.conf": "debug"},
            {"app.py": "print()", "old.log": None},
            {"app.conf": "normal", "old.log": "hi"},
        ],
        "app.conf",
        "debug",
    )


def test_deleted_in_the_middle():
    check(
        [
            {"app.conf": "debug"},
            {"app.py": "print()", "old.log": None},
            {"app.conf": "normal", "old.log": "hi"},
        ],
        "old.log",
        None,
    )


def test_in_the_middle():
    check([{}, {"app.py": "print()"}, {}], "app.py", "print()")


def test_unknown():
    check([{}, {}], "x", None)
