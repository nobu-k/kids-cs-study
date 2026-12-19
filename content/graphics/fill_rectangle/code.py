def fill_rectangle(
    canvas: Canvas, left: int, top: int, width: int, height: int, color: str
) -> None:
    """Colors all cells of a rectangle."""
    #: begin
    for y in range(top, top + height):
        for x in range(left, left + width):
            canvas[y][x] = color
    #: end
