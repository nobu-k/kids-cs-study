The clocks of two computers are never exactly the same. So a message can arrive "before" it was sent! To bring events into a sensible
order, Leslie Lamport had the idea to count **events** instead of seconds:

- Before each event of its own, a computer adds 1 to its counter.
- Each message contains the counter of the sender.
- Whoever **receives** a message sets its counter so that it is later than **both**: its own and that of the message.

```text
A:   1 ---- 2 (sends) -------------- 3
              \
B:   1 -------- 3 (receives) ------- 4          not 2, because the message is from time 2
```

### Your task

Write `receive`. It returns the new counter of the receiver.
