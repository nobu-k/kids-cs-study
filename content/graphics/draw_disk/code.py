def draw_disk(canvas: Canvas, cx: int, cy: int, radius: int, color: str) -> None:
    """Colors all cells that are at most `radius` away from the center."""
    #: begin
    for y, row in enumerate(canvas):
        for x in range(len(row)):
            if (x - cx) ** 2 + (y - cy) ** 2 <= radius**2:
                row[x] = color
    #: end
