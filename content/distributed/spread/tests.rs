fn test_a_thousand_computers() {
    let size = 32;
    let mut number: u64 = 1;
    let mut next = || {
        number = (number * 1103515245 + 12345) & 0x7FFF_FFFF;
        (number >> 12) as usize % (size * size)
    };
    let mut informed = HashSet::from([500]);
    for round in 0..30 {
        let cell = |i: usize| if informed.contains(&i) { 'o' } else { '2' };
        let row = |i: usize| (0..size).map(|j| cell(size * i + j)).collect();
        let rows: Vec<String> = (0..size).map(row).collect();
        let caption = format!("Round {round}: {} computers know it", informed.len());
        show_picture(&caption, &rows);
        if informed.len() == size * size {
            break;
        }
        let calls: Vec<usize> = (0..size * size).map(|_| next()).collect();
        informed = spread(&informed, &calls);
    }
    let what = "the number of informed computers at the end";
    check_equal(what, informed.len(), size * size);
}

#[track_caller]
fn check(informed: &[usize], calls: &[usize], expected: &[usize]) {
    let what = format!("spread of the news from {informed:?} with the calls {calls:?}");
    let result = spread(&informed.iter().copied().collect(), calls);
    check_equal(&what, result, expected.iter().copied().collect());
}

fn test_one_round() {
    check(&[0, 1], &[2, 3, 4, 5, 0, 0], &[0, 1, 2, 3]);
}

fn test_not_in_the_same_round() {
    // 0 tells 1. But 1 tells 2 only in the next round.
    check(&[0], &[1, 2, 0], &[0, 1]);
}

fn test_everybody_calls_the_same() {
    check(&[0, 1, 2], &[2, 2, 2, 2], &[0, 1, 2]);
}

fn main() {
    run_tests![
        test_a_thousand_computers,
        test_one_round,
        test_not_in_the_same_round,
        test_everybody_calls_the_same,
    ];
}
