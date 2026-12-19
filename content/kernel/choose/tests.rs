#[track_caller]
fn check(states: &str, last: usize, expected: Option<usize>) {
    let process = |letter: char| {
        let state = match letter {
            'r' => State::Ready,
            's' => State::Sleeping { wake_at: 99 },
            _ => State::Ended,
        };
        Process {
            state,
            ..Process::new(&[])
        }
    };
    let processes: Vec<Process> = states.chars().map(process).collect();
    let states: Vec<State> = processes.iter().map(|process| process.state).collect();
    let what = format!("choose with {states:?}, last = {last}");
    check_equal(&what, choose(&processes, last), expected);
}

fn test_skip_a_sleeping_one() {
    check("rrsr", 1, Some(3));
}

fn test_around_the_end() {
    check("errs", 2, Some(1));
}

fn test_only_the_last_one_is_ready() {
    check("ers", 1, Some(1));
}

fn test_nobody_is_ready() {
    check("es", 0, None);
}

fn main() {
    run_tests![
        test_skip_a_sleeping_one,
        test_around_the_end,
        test_only_the_last_one_is_ready,
        test_nobody_is_ready,
    ];
}
