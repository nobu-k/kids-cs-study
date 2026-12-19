At each tick of the clock, the kernel looks at the sleeping processes. Whoever has slept long enough becomes **ready**: it may run again as soon as it is its turn.

```text
now = 13
process 0   ready
process 1   sleeping until 13      -->  ready
process 2   sleeping until 20
process 3   ended                  stays ended
```

### Your task

Write `wake_up`. It changes the state of all processes whose time has come.

### Waiting for something else

A process that waits for a key or for a packet is treated in the same way: it sleeps, and the interrupt of the device wakes it up. So of the 300 processes on your computer, only two
or three are awake at the moment.
