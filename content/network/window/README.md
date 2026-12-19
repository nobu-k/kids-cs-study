A packet to another continent and its confirmation need a tenth of a second. If you wait each time, you can only send ten
packets per second. So send several packets before the first confirmation is back. They are in a **window**:

```text
confirmed        0  1     3
packets          0  1  2  3  4  5  6  7  8         the window has size 4
                      [2  3  4  5]
may be sent            2     4  5
```

The window begins at the **oldest packet that is not confirmed**. When it is confirmed, the window moves on.

### Your task

Write `window`. It returns the numbers of the packets in the window that are not confirmed. There are `count` packets, from 0
to `count - 1`.
