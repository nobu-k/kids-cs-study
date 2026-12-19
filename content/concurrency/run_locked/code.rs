const LOCKED_STEPS: [&str; 5] = ["lock", "read", "add", "write", "unlock"];

/// Returns the counter after two threads with a lock have finished.
fn run_locked(order: &[usize]) -> i32 {
    let mut lock = Lock::new();
    let mut counter = 0;
    let mut register = [0, 0];
    let mut position = [0, 0];
    while position != [5, 5] {
        for &thread in order {
            if position[thread] == 5 {
                continue;
            }
            let step = LOCKED_STEPS[position[thread]];
            //: bug
            // TODO: let the lock do its work
            //: begin
            if step == "lock" && !lock.try_lock(thread) {
                continue;
            }
            if step == "unlock" {
                lock.unlock(thread);
            }
            //: end
            match step {
                "read" => register[thread] = counter,
                "write" => counter = register[thread] + 1,
                _ => {}
            }
            position[thread] += 1;
        }
    }
    counter
}
