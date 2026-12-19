def scan_or_index(matches: int, pages: int) -> str:
    """Returns the cheaper way to find the rows: "index" or "scan"."""
    #: begin
    return "index" if matches < pages else "scan"
    #: end
