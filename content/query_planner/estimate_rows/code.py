def estimate_rows(
    counts: list[float], first: float, width: float, low: float, high: float
) -> float:
    """Estimates the number of rows between low and high."""
    rows = 0
    for i, count in enumerate(counts):
        start = first + i * width
        #: begin
        part = min(high, start + width) - max(low, start)
        if part > 0:
            rows += count * part / width
        #: end
    return rows
