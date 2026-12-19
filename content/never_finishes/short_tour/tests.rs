/// Checks that the tour visits every place once, and that it is not longer than `longest`.
#[track_caller]
fn check(places: &[Place], longest: f64) {
    let order = short_tour(places);
    check_equal(
        &format!("the first place of the tour {order:?}"),
        order.first(),
        Some(&0),
    );
    let mut sorted = order.clone();
    sorted.sort();
    check_equal(
        &format!("the places of the tour {order:?}, sorted"),
        sorted,
        (0..places.len()).collect(),
    );
    let length = tour_length(places, &order);
    if length > longest + 0.001 {
        panic!("the tour {order:?} is too long:\n  at most {longest}\n  but it has {length:.0}");
    }
}

fn test_one_place() {
    check(&[(5.0, 5.0)], 0.0);
}

fn test_there_and_back() {
    check(&[(0.0, 0.0), (3.0, 4.0)], 10.0);
}

fn test_along_a_street() {
    check(&[(0.0, 0.0), (30.0, 0.0), (10.0, 0.0), (20.0, 0.0)], 60.0);
}

fn test_around_a_square() {
    check(&[(0.0, 0.0), (10.0, 10.0), (0.0, 10.0), (10.0, 0.0)], 40.0);
}

fn test_seven_places() {
    check(&many_places(7), 380.0);
}

/// Places that look as if they were at random.
fn many_places(count: usize) -> Vec<Place> {
    (0..count)
        .map(|i| {
            let (x, y) = ((i * 7919 + 13) % 101, (i * 4729 + 50) % 97);
            (x as f64, y as f64)
        })
        .collect()
}

fn test_40_places() {
    check_finishes(
        "places",
        &[7, 8, 9, 10, 40],
        |count| short_tour(&many_places(count)).len(),
        40,
    );
    check(&many_places(40), 800.0);
}

fn main() {
    run_tests![
        test_one_place,
        test_there_and_back,
        test_along_a_street,
        test_around_a_square,
        test_seven_places,
        test_40_places,
    ];
}
