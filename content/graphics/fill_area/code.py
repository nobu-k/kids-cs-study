def fill_area(canvas: Canvas, x: int, y: int, color: str) -> None:
    """Paints the area with the same color around this cell."""
    old = canvas[y][x]
    if old == color:
        return
    stack = [(x, y)]
    #: begin
    while stack:
        x, y = stack.pop()
        if 0 <= y < len(canvas) and 0 <= x < len(canvas[0]) and canvas[y][x] == old:
            canvas[y][x] = color
            stack += [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
    #: end
