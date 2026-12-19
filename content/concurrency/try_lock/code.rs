/// Can be held by one thread at a time.
struct Lock {
    /// The number of the thread that has the lock.
    holder: Option<usize>,
}

impl Lock {
    fn new() -> Self {
        Lock { holder: None }
    }

    /// Gives the lock back.
    fn unlock(&mut self, thread: usize) {
        assert_eq!(self.holder, Some(thread), "another thread has the lock");
        self.holder = None;
    }

    /// Takes the lock if it is free. Returns whether that worked.
    fn try_lock(&mut self, thread: usize) -> bool {
        //: begin
        if self.holder.is_some() {
            return false;
        }
        self.holder = Some(thread);
        true
        //: end
    }
}
