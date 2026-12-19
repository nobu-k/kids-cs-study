def recover(log: list[tuple[Any, ...]]) -> dict[str, int]:
    """Returns the data after all complete transactions."""
    #: begin
    complete = {entry[1] for entry in log if entry[0] == "commit"}
    data = {}
    for name, transaction, *change in log:
        if name == "set" and transaction in complete:
            key, value = change
            data[key] = value
    return data
    #: end
