def merge_sort(numbers: list[int]) -> list[int]:
    """Returns a sorted list with the same numbers."""
    #: begin
    if len(numbers) < 2:
        return list(numbers)
    middle = len(numbers) // 2
    return merge(merge_sort(numbers[:middle]), merge_sort(numbers[middle:]))
    #: end
