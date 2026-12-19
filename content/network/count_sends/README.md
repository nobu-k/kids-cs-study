How does the sender find out that a packet was lost? The receiver **confirms** each packet. If there is no confirmation after
a while, the sender tries again:

```text
sender   --- packet 0 --->   receiver
sender   <-- confirmed ---   receiver
sender   --- packet 1 --x    lost
         (waiting)
sender   --- packet 1 --->   receiver
sender   x-- confirmed ---   the confirmation is lost
         (waiting)
sender   --- packet 1 --->   receiver          it arrives for the second time
sender   <-- confirmed ---   receiver
```

### Your task

Write `count_sends`. It sends a single packet until its confirmation arrives, and returns how often it was sent. `wire()` sends
something over the wire, and returns whether it has arrived.
