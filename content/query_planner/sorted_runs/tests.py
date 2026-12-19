def check(numbers: list[int], room: int, expected: list[list[int]]) -> None:
    check_equal(f"sorted_runs({numbers}, {room})", sorted_runs(numbers, room), expected)


def test_the_example():
    check([5, 2, 8, 1, 9, 4, 7, 3], 3, [[2, 5, 8], [1, 4, 9], [3, 7]])


def test_everything_fits():
    check([3, 1, 2], 10, [[1, 2, 3]])


def test_room_for_one_number():
    check([3, 1, 2], 1, [[3], [1], [2]])


def test_nothing_to_sort():
    check([], 4, [])
