def check(
    tables: list[list[int]], process: int, page: int, free_frame: int, expected: list[list[int]]
) -> None:
    what = f"write_page({tables}, {process}, {page}, {free_frame})"
    check_equal(what, write_page(tables, process, page, free_frame), expected)


def test_a_shared_page():
    check([[7, 8], [7, 8]], 1, 1, 9, [[7, 8], [7, 9]])


def test_an_own_page():
    check([[7, 8], [7, 9]], 1, 1, 5, [[7, 8], [7, 9]])


def test_shared_by_three():
    check([[1], [1], [1]], 0, 0, 2, [[2], [1], [1]])
