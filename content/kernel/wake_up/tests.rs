#[track_caller]
fn check(states: &[State], now: u64, expected: &[State]) {
    let with_state = |&state: &State| Process {
        state,
        ..Process::new(&[])
    };
    let mut processes: Vec<Process> = states.iter().map(with_state).collect();
    wake_up(&mut processes, now);
    let actual: Vec<State> = processes.iter().map(|process| process.state).collect();
    check_equal(&format!("{states:?} at {now}"), actual, expected.to_vec());
}

const UNTIL_13: State = State::Sleeping { wake_at: 13 };
const UNTIL_20: State = State::Sleeping { wake_at: 20 };

fn test_one_wakes_up() {
    let before = [State::Ready, UNTIL_13, UNTIL_20, State::Ended];
    check(
        &before,
        13,
        &[State::Ready, State::Ready, UNTIL_20, State::Ended],
    );
}

fn test_too_early() {
    check(&[UNTIL_13], 12, &[UNTIL_13]);
}

fn test_much_too_late() {
    check(&[UNTIL_13, UNTIL_20], 99, &[State::Ready, State::Ready]);
}

fn main() {
    run_tests![test_one_wakes_up, test_too_early, test_much_too_late,];
}
