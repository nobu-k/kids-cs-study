def check(processes: list[tuple[int, str]], wanted: int, expected: int) -> None:
    check_equal(f"number_inside({processes}, {wanted})", number_inside(processes, wanted), expected)


def test_the_first_ones():
    check([(840, "shop"), (841, "blog"), (902, "shop"), (955, "shop")], 840, 1)
    check([(840, "shop"), (841, "blog"), (902, "shop"), (955, "shop")], 841, 1)


def test_the_third_one():
    check([(840, "shop"), (841, "blog"), (902, "shop"), (955, "shop")], 955, 3)


def test_alone():
    check([(7, "x")], 7, 1)
