const A: Board = [1, 2, 3, 4, 5, 6, 7, 0, 8];
const B: Board = [1, 2, 3, 4, 5, 0, 7, 8, 6];

/// `known` is the number of moves to GOAL over B, if it has been found already.
#[track_caller]
fn check(moves_to_a: usize, known: Option<usize>, expected: bool) {
    let mut moves = HashMap::from([(A, moves_to_a)]);
    let mut previous = HashMap::from([(A, None)]);
    if let Some(known) = known {
        moves.insert(GOAL, known);
        previous.insert(GOAL, Some(B));
    }
    let what = format!(
        "improve(GOAL, A, &mut moves, &mut previous) with {moves_to_a} moves to A and {known:?} to GOAL"
    );
    let result = improve(GOAL, A, &mut moves, &mut previous);
    check_equal(&what, result, expected);
    let (best, before) = if expected {
        (Some(moves_to_a + 1), A)
    } else {
        (known, B)
    };
    check_equal(
        &format!("{what}. The moves to GOAL"),
        moves.get(&GOAL).copied(),
        best,
    );
    check_equal(
        &format!("{what}. The board before GOAL"),
        previous[&GOAL],
        Some(before),
    );
}

fn test_a_new_board() {
    check(2, None, true);
}

fn test_a_shorter_way() {
    check(2, Some(9), true);
}

fn test_a_longer_way() {
    check(6, Some(3), false);
}

fn test_the_same_number_of_moves() {
    check(2, Some(3), false);
}

fn main() {
    run_tests![
        test_a_new_board,
        test_a_shorter_way,
        test_a_longer_way,
        test_the_same_number_of_moves,
    ];
}
