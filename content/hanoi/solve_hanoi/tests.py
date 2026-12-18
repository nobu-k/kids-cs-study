def test_one_disk():
    check_equal("solve_hanoi(1)", solve_hanoi(1), [[[1], [], []], [[], [], [1]]])


def test_two_disks():
    expected = [[[2, 1], [], []], [[2], [1], []], [[], [1], [2]], [[], [], [2, 1]]]
    check_equal("solve_hanoi(2)", solve_hanoi(2), expected)


def test_no_disks():
    check_equal("solve_hanoi(0)", solve_hanoi(0), [[[], [], []]])


def test_four_disks():
    situations = solve_hanoi(4)
    for towers in situations or []:
        print("   ".join(" ".join(map(str, tower)).ljust(7, ".") for tower in towers))
    check_equal("the number of situations", len(situations), 16)
    check_equal("the first situation", situations[0], [[4, 3, 2, 1], [], []])
    check_equal("the last situation", situations[-1], [[], [], [4, 3, 2, 1]])


def test_all_towers_are_sorted():
    for towers in solve_hanoi(8):
        ordered = [sorted(tower, reverse=True) for tower in towers]
        check_equal("the towers", towers, ordered)
