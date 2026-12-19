def check(
    counts: list[float], first: float, width: float, low: float, high: float, expected: float
) -> None:
    what = f"estimate_rows({counts}, {first}, {width}, {low}, {high})"
    check_close(what, estimate_rows(counts, first, width, low, high), expected)


def test_half_of_two_buckets():
    check([400.0, 1000.0], 1800.0, 100.0, 1850.0, 1950.0, 700.0)


def test_everything():
    check([400.0, 1000.0, 50.0], 1800.0, 100.0, 1800.0, 2100.0, 1450.0)


def test_a_small_part_of_one_bucket():
    check([400.0, 1000.0], 1800.0, 100.0, 1910.0, 1920.0, 100.0)


def test_outside():
    check([400.0, 1000.0], 1800.0, 100.0, 2500.0, 2600.0, 0.0)
