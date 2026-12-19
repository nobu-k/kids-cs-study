How does the processor find out that a packet has arrived? It could ask the network card all the time, but that wastes time. Instead, the card sends an **interrupt**: the processor
stops its work, looks after the packet, and goes on.

With a million packets per second, it would do nothing else. So the card waits a moment after the first packet, and reports all that have arrived **together**:

```text
wait = 10
packets      3  5  9        14 16        40
interrupts            13          24           50
             three together   two together     one
```

### Your task

Write `count_interrupts`. `times` are the sorted arrival times. An interrupt comes `wait` after the first packet that has not been reported. A packet that arrives exactly
at this moment is too late for it.

### The price

Each packet can be reported a little later. For a film, nobody notices. For a game, players do.
