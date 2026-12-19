def join_packets(packets: list[tuple[int, str]], count: int) -> str | None:
    """Returns the message, or None if a packet is missing."""
    #: begin
    parts = dict(packets)
    if len(parts) < count:
        return None
    return "".join(parts[number] for number in range(count))
    #: end
