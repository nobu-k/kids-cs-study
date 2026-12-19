def check(used: list[bool], files: list[list[int]], expected: tuple[list[int], list[int]]) -> None:
    check_equal(f"check_disk({used}, {files})", check_disk(used, files), expected)


def test_one_of_each_kind():
    check([True, True, True, False, True], [[0, 1], [1, 4]], ([2], [1]))


def test_everything_is_fine():
    check([True, True, False], [[1], [0]], ([], []))


def test_no_files():
    check([True, False, True], [], ([0, 2], []))


def test_shared_by_three_files():
    check([True, True], [[0, 1], [0], [0]], ([], [0]))
