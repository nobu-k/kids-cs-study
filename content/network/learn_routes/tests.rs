#[track_caller]
fn check(
    known: &[(&'static str, u32)],
    heard: &[(&'static str, u32)],
    cost: u32,
    changed: bool,
    expected: &[(&'static str, u32)],
) {
    let mut known: Distances = known.iter().copied().collect();
    let heard: Distances = heard.iter().copied().collect();
    let what = format!("learn_routes(&mut {known:?}, &{heard:?}, {cost})");
    check_equal(&what, learn_routes(&mut known, &heard, cost), changed);
    check_equal(
        "the distances after that",
        known,
        expected.iter().copied().collect(),
    );
}

fn test_a_new_destination() {
    let heard = [("B", 0), ("C", 1), ("A", 4)];
    check(
        &[("A", 0), ("B", 4)],
        &heard,
        4,
        true,
        &[("A", 0), ("B", 4), ("C", 5)],
    );
}

fn test_a_shorter_way() {
    let known = [("A", 0), ("B", 4), ("C", 5), ("D", 1)];
    let expected = [("A", 0), ("B", 4), ("C", 3), ("D", 1)];
    check(&known, &[("D", 0), ("C", 2), ("B", 3)], 1, true, &expected);
}

fn test_nothing_new() {
    let known = [("A", 0), ("B", 4)];
    check(&known, &[("B", 0), ("A", 4)], 4, false, &known);
}

fn test_a_whole_network() {
    let wires = [
        ("A", "B", 4),
        ("A", "C", 1),
        ("C", "B", 2),
        ("B", "D", 5),
        ("C", "D", 9),
    ];
    let mut routers: BTreeMap<&str, Distances> = ["A", "B", "C", "D"]
        .into_iter()
        .map(|name| (name, Distances::from([(name, 0)])))
        .collect();
    let mut changed = true;
    let mut rounds = 0;
    while changed && rounds < 20 {
        changed = false;
        rounds += 1;
        for (one, other, cost) in wires {
            for (one, other) in [(one, other), (other, one)] {
                let heard = routers[other].clone();
                changed |= learn_routes(routers.get_mut(one).unwrap(), &heard, cost);
            }
        }
    }
    let expected = Distances::from([("A", 0), ("B", 3), ("C", 1), ("D", 8)]);
    check_equal(
        "what router A knows at the end",
        routers["A"].clone(),
        expected,
    );
}

fn main() {
    run_tests![
        test_a_new_destination,
        test_a_shorter_way,
        test_nothing_new,
        test_a_whole_network,
    ];
}
