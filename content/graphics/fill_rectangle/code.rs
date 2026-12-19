/// Colors all cells of a rectangle.
fn fill_rectangle(
    canvas: &mut Canvas,
    left: usize,
    top: usize,
    width: usize,
    height: usize,
    color: char,
) {
    //: begin
    for y in top..top + height {
        for x in left..left + width {
            canvas[y][x] = color;
        }
    }
    //: end
}
