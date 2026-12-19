def insertion_sort(numbers: list[int]) -> None:
    """Sorts the list `numbers` itself."""
    #: begin
    for i in range(1, len(numbers)):
        number = numbers[i]
        gap = i
        while gap > 0 and numbers[gap - 1] > number:
            numbers[gap] = numbers[gap - 1]
            gap -= 1
        numbers[gap] = number
    #: end
