def test_a_free_lock():
    lock = Lock()
    check_equal("try_lock(0)", lock.try_lock(0), True)
    check_equal("the holder", lock.holder, 0)


def test_somebody_has_it():
    lock = Lock()
    lock.try_lock(0)
    check_equal("try_lock(1) while thread 0 has the lock", lock.try_lock(1), False)
    check_equal("the holder", lock.holder, 0)


def test_after_unlock():
    lock = Lock()
    lock.try_lock(0)
    lock.unlock(0)
    check_equal("try_lock(1) after thread 0 has given it back", lock.try_lock(1), True)
    check_equal("the holder", lock.holder, 1)
