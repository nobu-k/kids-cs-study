/// Colors the cells between two points.
fn draw_line(canvas: &mut Canvas, x0: i32, y0: i32, x1: i32, y1: i32, color: char) {
    //: begin
    let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
    for i in 0..=steps {
        let part = i as f64 / steps as f64;
        let x = x0 as f64 + (x1 - x0) as f64 * part;
        let y = y0 as f64 + (y1 - y0) as f64 * part;
        canvas[y.round() as usize][x.round() as usize] = color;
    }
    //: end
}
