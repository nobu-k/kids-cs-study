def next_greater(numbers: list[int]) -> list[int | None]:
    """Finds for each number the first one after it that is greater.

    Returns a list with the answer, or None, for each position.
    """
    #: begin
    result: list[int | None] = [None] * len(numbers)
    waiting = Stack()
    for i in range(len(numbers)):
        while len(waiting) > 0 and numbers[waiting.peek()] < numbers[i]:
            result[waiting.pop()] = numbers[i]
        waiting.push(i)
    return result
    #: end
