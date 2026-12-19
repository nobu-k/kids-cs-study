def check(
    count: int, source: int, target: int, spare: int, expected: list[tuple[int, int]]
) -> None:
    what = f"find_moves({count}, {source}, {target}, {spare})"
    check_equal(what, find_moves(count, source, target, spare), expected)


def test_no_disks():
    check(0, 0, 2, 1, [])


def test_one_disk():
    check(1, 0, 2, 1, [(0, 2)])
    check(1, 1, 0, 2, [(1, 0)])


def test_two_disks():
    check(2, 0, 2, 1, [(0, 1), (0, 2), (1, 2)])
    check(2, 2, 1, 0, [(2, 0), (2, 1), (0, 1)])


def test_three_disks():
    expected = [(0, 2), (0, 1), (2, 1), (0, 2), (1, 0), (1, 2), (0, 2)]
    check(3, 0, 2, 1, expected)


def test_ten_disks():
    moves = find_moves(10, 0, 2, 1)
    check_equal("the number of moves for 10 disks", len(moves), 1023)
    towers = [list(range(10, 0, -1)), [], []]
    for source, target in moves:
        disk = towers[source].pop()
        if towers[target] and towers[target][-1] < disk:
            raise CheckFailed(f"the disk {disk} was put on the disk {towers[target][-1]}")
        towers[target].append(disk)
    check_equal("the towers at the end", towers, [[], [], list(range(10, 0, -1))])
