def draw_disk(canvas, cx, cy, radius, color):
    """Colors all cells that are at most `radius` away from the center."""
    #: begin
    for y, row in enumerate(canvas):
        for x in range(len(row)):
            if (x - cx) ** 2 + (y - cy) ** 2 <= radius**2:
                row[x] = color
    #: end
