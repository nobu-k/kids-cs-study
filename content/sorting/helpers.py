# Functions used by the tests.
def many_numbers(count: int, limit: int) -> list[int]:
    """Returns `count` numbers below `limit` in a mixed order."""
    numbers = []
    state = 12345
    for _ in range(count):
        state = (state * 1103515245 + 12345) % 2**31
        numbers.append(state // 65536 % limit)
    return numbers
