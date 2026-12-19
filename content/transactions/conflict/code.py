def conflict(first: Step, second: Step) -> bool:
    """Returns whether the order of the two steps matters."""
    #: begin
    other_transaction = first[0] != second[0]
    same_item = first[2] == second[2]
    return other_transaction and same_item and "write" in (first[1], second[1])
    #: end
