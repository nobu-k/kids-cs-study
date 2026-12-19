def read_rows(data: list[int]) -> list[tuple[int, str]]:
    """Returns the rows in a list of bytes, as pairs of number and name."""
    rows = []
    position = 0
    while position < len(data):
        #: bug
        # TODO: read one row, and move to the next one
        break
        #: begin
        number = int.from_bytes(data[position : position + 4], "big")
        start = position + 5
        end = start + data[position + 4]
        rows.append((number, bytes(data[start:end]).decode()))
        position = end
        #: end
    return rows
