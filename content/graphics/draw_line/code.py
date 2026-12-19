def draw_line(canvas: Canvas, x0: int, y0: int, x1: int, y1: int, color: str) -> None:
    """Colors the cells between two points."""
    #: begin
    steps = max(abs(x1 - x0), abs(y1 - y0), 1)
    for i in range(steps + 1):
        x = round(x0 + (x1 - x0) * i / steps)
        y = round(y0 + (y1 - y0) * i / steps)
        canvas[y][x] = color
    #: end
