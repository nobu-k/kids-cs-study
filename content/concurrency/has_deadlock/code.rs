/// ("lock", n) or ("unlock", n)
type Step = (&'static str, usize);

/// Executes a step. Returns false if the thread has to wait.
fn try_step(locks: &mut [Lock], thread: usize, (name, number): Step) -> bool {
    if name == "lock" {
        return locks[number].try_lock(thread);
    }
    locks[number].unlock(thread);
    true
}

/// Returns whether the threads block each other. The order is repeated.
fn has_deadlock(programs: &[Vec<Step>; 2], order: &[usize]) -> bool {
    let mut locks = [Lock::new(), Lock::new()];
    let mut left = programs.clone();
    //: begin
    while left.iter().any(|steps| !steps.is_empty()) {
        let mut moved = false;
        for &thread in order {
            if !left[thread].is_empty() && try_step(&mut locks, thread, left[thread][0]) {
                left[thread].remove(0);
                moved = true;
            }
        }
        if !moved {
            return true;
        }
    }
    false
    //: end
}
