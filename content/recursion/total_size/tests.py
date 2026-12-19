def check(item: Item, expected: int) -> None:
    check_equal(f"total_size({item})", total_size(item), expected)


def test_file():
    check(5, 5)


def test_folder_with_files():
    check([3, 10, 4], 17)


def test_folder_in_a_folder():
    check([3, [10, 4]], 17)


def test_many_levels():
    check([3, [10, [4]], 5], 22)


def test_empty_folder():
    check([], 0)


def test_empty_folders_inside():
    check([[], [[]], 7], 7)


def test_100_levels():
    item = 1
    for _ in range(100):
        item = [item, 2]
    check_equal("the size of 100 folders in each other", total_size(item), 201)
