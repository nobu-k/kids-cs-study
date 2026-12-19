type Point = (f64, f64);

/// Returns the position of the center that is closest to the point.
fn nearest_center(centers: &[Point], point: Point) -> usize {
    //: begin
    let distance = |i: usize| {
        let (x, y) = centers[i];
        (x - point.0).powi(2) + (y - point.1).powi(2)
    };
    (0..centers.len())
        .min_by(|&a, &b| distance(a).total_cmp(&distance(b)))
        .unwrap()
    //: end
}
