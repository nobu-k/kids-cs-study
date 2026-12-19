Locks mean waiting. A long report that reads the whole table would block everybody who wants to write. So most databases do something else: a change does
not overwrite the old value, but adds a new **version**.

```text
balance     time 10: 100     time 20: 80     time 30: 50

a transaction that began at 25 sees 80, even if it asks at time 40
```

Each transaction sees the data as it was **when it began**, like on a photo. So readers never wait for writers, and writers never wait for readers. This is
called MVCC: *multi-version concurrency control*.

### Your task

Write `visible`. `versions` contains pairs of a time and a value, the oldest first. Return the value that a transaction with the time `snapshot` sees, or
`None` if the item did not exist yet.
