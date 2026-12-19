def check(field: int, expected: int) -> None:
    check_equal(f"grains({field})", grains(field), expected)


def test_first_field():
    check(1, 1)


def test_next_fields():
    check(2, 2)
    check(3, 4)
    check(4, 8)


def test_field_10():
    check(10, 512)


def test_the_last_field_of_the_board():
    check_finishes("fields", [16, 18, 20, 22, 64], grains, 9223372036854775808)
