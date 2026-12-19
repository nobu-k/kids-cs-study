/// Paints the area with the same color around this cell.
fn fill_area(canvas: &mut Canvas, x: usize, y: usize, color: char) {
    let old = canvas[y][x];
    if old == color {
        return;
    }
    let mut stack = vec![(x, y)];
    //: begin
    while let Some((x, y)) = stack.pop() {
        if y < canvas.len() && x < canvas[0].len() && canvas[y][x] == old {
            canvas[y][x] = color;
            // To the left of 0 is a huge number, which is outside.
            let (left, above) = (x.wrapping_sub(1), y.wrapping_sub(1));
            stack.extend([(x + 1, y), (left, y), (x, y + 1), (x, above)]);
        }
    }
    //: end
}
