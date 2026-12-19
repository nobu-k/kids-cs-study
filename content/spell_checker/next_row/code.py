def next_row(previous: list[int], letter: str, word: str) -> list[int]:
    """Returns the row of the edit table below `previous`, for one more `letter`."""
    #: begin
    row = [previous[0] + 1]
    for j in range(1, len(word) + 1):
        if word[j - 1] == letter:
            row.append(previous[j - 1])
        else:
            row.append(1 + min(previous[j - 1], previous[j], row[j - 1]))
    return row
    #: end
