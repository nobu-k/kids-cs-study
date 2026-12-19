type Place = (f64, f64);

fn distance(a: Place, b: Place) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// Returns the length of a tour, including the way back to its beginning.
fn tour_length(places: &[Place], order: &[usize]) -> f64 {
    let next = order.iter().cycle().skip(1);
    order
        .iter()
        .zip(next)
        .map(|(&a, &b)| distance(places[a], places[b]))
        .sum()
}

/// Returns the numbers of all places in the order of a short tour, beginning with 0.
fn short_tour(places: &[Place]) -> Vec<usize> {
    //: bug
    let mut order: Vec<usize> = (0..places.len()).collect();
    let mut best = order.clone();
    try_all(places, &mut order, 1, &mut best);
    best
}

/// Tries all orders of the places from position `fixed` on.
fn try_all(places: &[Place], order: &mut Vec<usize>, fixed: usize, best: &mut Vec<usize>) {
    if fixed >= order.len() {
        if tour_length(places, order) < tour_length(places, best) {
            *best = order.clone();
        }
        return;
    }
    for i in fixed..order.len() {
        order.swap(fixed, i);
        try_all(places, order, fixed + 1, best);
        order.swap(fixed, i);
    }
    //: begin
    let mut order = vec![0];
    let mut left: Vec<usize> = (1..places.len()).collect();
    while !left.is_empty() {
        let here = places[order[order.len() - 1]];
        let mut nearest = 0;
        for i in 1..left.len() {
            if distance(here, places[left[i]]) < distance(here, places[left[nearest]]) {
                nearest = i;
            }
        }
        order.push(left.remove(nearest));
    }
    order
    //: end
}
