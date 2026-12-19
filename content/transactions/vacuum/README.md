If nothing is ever overwritten, the database grows with each change. When can an old version go? When **nobody** can see it anymore. It is enough to ask the
oldest transaction that is still running:

```text
time 10: 100     time 20: 80     time 30: 50     time 40: 70

the oldest transaction began at 35:   it sees 50
100 and 80 can go                     all others see 50 or 70
```

Databases do this in the background. PostgreSQL calls it *vacuum*.

### Your task

Write `vacuum`. It returns the versions that are still necessary. `oldest` is the time of the oldest running transaction.

### A trap

Somebody begins a transaction, and goes to lunch. As long as it is open, no version after it can be deleted, and the disk gets full.
