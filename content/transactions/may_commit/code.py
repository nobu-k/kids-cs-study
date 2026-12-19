def may_commit(began: int, writes: list[str], commits: list[tuple[int, str]]) -> bool:
    """Returns whether nobody else has written these items since the beginning."""
    #: begin
    return not any(time > began and item in writes for time, item in commits)
    #: end
