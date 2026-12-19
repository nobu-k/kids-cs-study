def may_lock(locks: list[tuple[int, str]], transaction: int, kind: str) -> bool:
    """Returns whether the transaction may take a lock of this kind now."""
    #: begin
    others = [held for owner, held in locks if owner != transaction]
    if kind == "read":
        return "write" not in others
    return not others
    #: end
