/// Returns the centers after each has moved to the middle of its points.
fn move_centers(points: &[Point], centers: &[Point]) -> Vec<Point> {
    let mut result: Vec<Point> = Vec::new();
    for (i, &center) in centers.iter().enumerate() {
        //: begin
        let mut own = points.to_vec();
        own.retain(|&point| nearest_center(centers, point) == i);
        if own.is_empty() {
            result.push(center);
            continue;
        }
        let x: f64 = own.iter().map(|point| point.0).sum();
        let y: f64 = own.iter().map(|point| point.1).sum();
        result.push((x / own.len() as f64, y / own.len() as f64));
        //: end
    }
    result
}
