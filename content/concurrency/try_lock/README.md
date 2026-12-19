The three steps should belong together, and nobody should interrupt them. The usual tool for this is a **lock**. It works like
the key of a bathroom: there is only one, and who wants to enter needs it.

- `try_lock(thread)` takes the lock if it is free.
- `unlock(thread)` gives it back. Only the thread that has it can do this.

### Your task

Write `try_lock`. It returns whether the thread has got the lock. The other method is provided.
