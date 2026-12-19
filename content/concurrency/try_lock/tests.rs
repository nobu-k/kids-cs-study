fn test_a_free_lock() {
    let mut lock = Lock::new();
    check_equal("try_lock(0)", lock.try_lock(0), true);
    check_equal("the holder", lock.holder, Some(0));
}

fn test_somebody_has_it() {
    let mut lock = Lock::new();
    lock.try_lock(0);
    let result = lock.try_lock(1);
    check_equal("try_lock(1) while thread 0 has the lock", result, false);
    check_equal("the holder", lock.holder, Some(0));
}

fn test_after_unlock() {
    let mut lock = Lock::new();
    lock.try_lock(0);
    lock.unlock(0);
    let result = lock.try_lock(1);
    check_equal("try_lock(1) after thread 0 has given it back", result, true);
    check_equal("the holder", lock.holder, Some(1));
}

fn main() {
    run_tests![test_a_free_lock, test_somebody_has_it, test_after_unlock];
}
