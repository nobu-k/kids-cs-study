def next_hop(table: list[tuple[str, str]], address: str) -> str:
    """Returns where a packet to this address is sent next."""
    #: begin
    fitting = [(len(start), name) for start, name in table if address.startswith(start)]
    return max(fitting)[1]
    #: end
