def test_three_disks():
    check_equal("new_towers(3)", new_towers(3), [[3, 2, 1], [], []])


def test_one_disk():
    check_equal("new_towers(1)", new_towers(1), [[1], [], []])


def test_no_disks():
    check_equal("new_towers(0)", new_towers(0), [[], [], []])


def test_the_towers_are_different_lists():
    towers = new_towers(2)
    towers[1].append(7)
    check_equal("the last tower after a change of the second one", towers[2], [])
