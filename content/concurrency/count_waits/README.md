Often, one thread produces something, and another one uses it. For example, one loads a video from the internet, and the
other one shows it. Between them is a **buffer** with a limited size. It is a queue.

- Thread 0, the **producer**, adds an element. If the buffer is full, it has to wait.
- Thread 1, the **consumer**, takes an element. If the buffer is empty, it has to wait.

### Your task

Write `count_waits`. It goes through the turns in `order`, and returns how many turns each thread had to wait, as
`[producer, consumer]`. You need not store the elements themselves. Their number is enough.
