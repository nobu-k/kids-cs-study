def insert_at(numbers: list[int], position: int, value: int) -> None:
    """Inserts `value` at the index `position`."""
    #: bug
    numbers.append(value)
    for i in range(position, len(numbers) - 1):
        numbers[i + 1] = numbers[i]
    numbers[position] = value
    #: begin
    numbers.append(value)
    for i in reversed(range(position, len(numbers) - 1)):
        numbers[i + 1] = numbers[i]
    numbers[position] = value
    #: end
