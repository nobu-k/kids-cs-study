def last_step(a: str, b: str, table: list[list[int]], i: int, j: int) -> str:
    """Returns how the entry in row `i` and column `j` of the table from edit_table came about.

    This is "keep", "replace", "delete" or "insert".
    """
    #: begin
    if i > 0 and j > 0:
        if a[i - 1] == b[j - 1]:
            return "keep"
        if table[i - 1][j - 1] == table[i][j] - 1:
            return "replace"
    if i > 0 and table[i - 1][j] == table[i][j] - 1:
        return "delete"
    return "insert"
    #: end
