fn after(call: Call) -> (State, Vec<i64>) {
    let mut process = Process::new(&[]);
    process.value = 42;
    let mut output = vec![7];
    serve(&mut process, call, 10, &mut output);
    (process.state, output)
}

fn test_print() {
    check_equal(
        "the state and the output after print",
        after(Call::Print),
        (State::Ready, vec![7, 42]),
    );
}

fn test_sleep() {
    let expected = (State::Sleeping { wake_at: 13 }, vec![7]);
    check_equal(
        "the state and the output after sleep 3, at the time 10",
        after(Call::Sleep(3)),
        expected,
    );
}

fn test_exit() {
    check_equal(
        "the state and the output after exit",
        after(Call::Exit),
        (State::Ended, vec![7]),
    );
}

fn main() {
    run_tests![test_print, test_sleep, test_exit,];
}
