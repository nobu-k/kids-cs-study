def fill_rectangle(canvas, left, top, width, height, color):
    """Colors all cells of a rectangle."""
    #: begin
    for y in range(top, top + height):
        for x in range(left, left + width):
            canvas[y][x] = color
    #: end
