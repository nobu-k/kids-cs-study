/// Colors all cells that are at most `radius` away from the center.
fn draw_disk(canvas: &mut Canvas, cx: i32, cy: i32, radius: i32, color: char) {
    //: begin
    for (y, row) in canvas.iter_mut().enumerate() {
        for (x, cell) in row.iter_mut().enumerate() {
            if (x as i32 - cx).pow(2) + (y as i32 - cy).pow(2) <= radius.pow(2) {
                *cell = color;
            }
        }
    }
    //: end
}
