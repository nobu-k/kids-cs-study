def divisible_table() -> dict[tuple[str, str], str]:
    """Returns the table of an automaton for binary numbers that are divisible by 3."""
    #: begin
    return {
        ("0", "0"): "0",
        ("0", "1"): "1",
        ("1", "0"): "2",
        ("1", "1"): "0",
        ("2", "0"): "1",
        ("2", "1"): "2",
    }
    #: end
