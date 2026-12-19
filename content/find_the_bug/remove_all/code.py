def remove_all(numbers: list[int], value: int) -> None:
    """Removes each element of `numbers` that is equal to `value`."""
    #: bug
    i = 0
    while i < len(numbers):
        if numbers[i] == value:
            del numbers[i]
        i += 1
    #: begin
    i = 0
    while i < len(numbers):
        if numbers[i] == value:
            del numbers[i]
        else:
            i += 1
    #: end
