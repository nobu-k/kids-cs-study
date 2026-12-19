def check(tickets: list[int], number: int, expected: int) -> None:
    check_equal(f"draw({tickets}, {number})", draw(tickets, number), expected)


def test_the_example():
    check([5, 2, 3], 6, 1)


def test_first_and_last_ticket():
    check([5, 2, 3], 0, 0)
    check([5, 2, 3], 9, 2)


def test_at_the_borders():
    check([5, 2, 3], 4, 0)
    check([5, 2, 3], 5, 1)
    check([5, 2, 3], 7, 2)


def test_a_task_without_tickets():
    check([2, 0, 2], 2, 2)
