def estimate_rows(counts, first, width, low, high):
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
