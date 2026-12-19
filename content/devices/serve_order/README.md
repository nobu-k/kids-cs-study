A hard disk has an arm that moves over the tracks, and this takes milliseconds. Many programs want something at the same time. In the order in which they came, the arm would fly
back and forth:

```text
the arm is at 50, requests:  95  10  60  20

as they came     50 -> 95 -> 10 -> 60 -> 20      220 tracks
like an elevator 50 -> 60 -> 95 -> 20 -> 10      130 tracks
```

An elevator does not serve the calls in order either. It goes up as long as there is something to do above, and then down.

### Your task

Write `serve_order`. The arm is at the track `head`. It goes up first, and serves all requests on its way, including one at `head` itself. Then it goes down for the others.

### And without an arm?

An SSD has no moving parts, so the order does not matter. But it has another problem, which you will see later.
