# A key and its value, or None if the key has been deleted.
type Row = tuple[str, str | None]


def merge(newer: list[Row], older: list[tuple[str, str]]) -> list[Row]:
    """Merges two sorted tables. If a key is in both, the newer pair wins."""
    merged = []
    i = j = 0
    while i < len(newer) and j < len(older):
        #: bug
        # TODO: take the pair with the smaller key
        break
        #: begin
        if newer[i][0] <= older[j][0]:
            if newer[i][0] == older[j][0]:
                j += 1
            merged.append(newer[i])
            i += 1
        else:
            merged.append(older[j])
            j += 1
        #: end
    return merged + newer[i:] + older[j:]
