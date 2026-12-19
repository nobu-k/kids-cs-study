def best_shifts(payments: list[int]) -> int:
    """Returns the largest sum of payments without two days in a row."""
    #: begin
    # The best sums up to the day before yesterday, and up to yesterday.
    earlier, best = 0, 0
    for payment in payments:
        earlier, best = best, max(best, earlier + payment)
    return best
    #: end
