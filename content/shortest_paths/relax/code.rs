impl Graph {
    /// Improves the distance of `edge.target` if the way through `source` is
    /// shorter. A distance is `None` if no way is known. Returns whether there was
    /// an improvement.
    fn relax(distances: &mut [Option<i64>], source: usize, edge: &Edge) -> bool {
        //: begin
        let Some(distance) = distances[source] else {
            return false;
        };
        let distance = distance + edge.weight;
        if let Some(best) = distances[edge.target]
            && best <= distance
        {
            return false;
        }
        distances[edge.target] = Some(distance);
        true
        //: end
    }
}
