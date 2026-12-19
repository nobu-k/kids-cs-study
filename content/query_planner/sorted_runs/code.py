def sorted_runs(numbers: list[int], room: int) -> list[list[int]]:
    """Returns sorted pieces of the numbers, with at most `room` numbers each."""
    #: begin
    return [sorted(numbers[i : i + room]) for i in range(0, len(numbers), room)]
    #: end
