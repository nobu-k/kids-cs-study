class Lock:
    """Can be held by one thread at a time."""

    def __init__(self) -> None:
        # The number of the thread that has the lock, or None.
        self.holder: int | None = None

    def unlock(self, thread: int) -> None:
        """Gives the lock back."""
        if self.holder != thread:
            raise ValueError(f"thread {thread} does not have the lock")
        self.holder = None

    def try_lock(self, thread: int) -> bool:
        """Takes the lock if it is free. Returns whether that worked."""
        #: begin
        if self.holder is not None:
            return False
        self.holder = thread
        return True
        #: end
