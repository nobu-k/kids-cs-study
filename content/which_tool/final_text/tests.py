def check(line: str, expected: list[str]) -> None:
    commands = line.split()
    check_equal(f"final_text({commands})", final_text(commands), expected)


def test_only_words():
    check("good morning", ["good", "morning"])


def test_undo():
    check("good morning undo", ["good"])
    check("good morning undo night", ["good", "night"])


def test_undo_several_times():
    check("a b c undo undo", ["a"])


def test_redo():
    check("a b c undo undo redo", ["a", "b"])
    check("a b c undo undo redo redo", ["a", "b", "c"])


def test_nothing_to_undo():
    check("undo a undo undo b", ["b"])


def test_nothing_to_redo():
    check("a redo b", ["a", "b"])


def test_no_redo_after_a_new_word():
    check("good morning undo undo redo night redo", ["good", "night"])
