def choose_numbers(numbers: list[int], total: int) -> list[list[int]]:
    """Returns all ways to choose some of the positive `numbers` with the sum `total`."""
    ways = []
    search(numbers, total, [], ways)
    return ways


def search(
    numbers: list[int], total: int, chosen: list[int], ways: list[list[int]]
) -> None:
    """Adds to `ways` all ways to reach the rest `total`, after `chosen` was chosen."""
    #: bug
    if total == 0:
        ways.append(list(chosen))
        return
    for i, number in enumerate(numbers):
        if number <= total:
            chosen.append(number)
            search(numbers[i + 1 :], total - number, chosen, ways)
    #: begin
    if total == 0:
        ways.append(list(chosen))
        return
    for i, number in enumerate(numbers):
        if number <= total:
            chosen.append(number)
            search(numbers[i + 1 :], total - number, chosen, ways)
            chosen.pop()
    #: end
