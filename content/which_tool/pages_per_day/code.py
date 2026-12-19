def pages_per_day(books: list[int], days: int) -> int:
    """Returns the smallest number of pages per day with which the books take at most `days` days."""
    #: begin
    low, high = 1, max(books)
    while low < high:
        middle = (low + high) // 2
        # A book that does not fill its last day takes this day, too.
        needed = sum((book + middle - 1) // middle for book in books)
        if needed <= days:
            high = middle
        else:
            low = middle + 1
    return low
    #: end
