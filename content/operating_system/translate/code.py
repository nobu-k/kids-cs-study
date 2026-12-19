def translate(page_table: dict[int, int], address: int) -> int | None:
    """Returns the real address, or None if the page is not in the memory."""
    #: begin
    page, place = divmod(address, 100)
    if page not in page_table:
        return None
    return page_table[page] * 100 + place
    #: end
