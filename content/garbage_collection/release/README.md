There is a way without long breaks: each object knows **how many references** lead to it. If the last one disappears, the
object can be removed at once.

```text
variable -> 1 -> 2 -> 3        counts:  1: 1   2: 1   3: 2
                      ^
variable -> 4 --------+        4: 1
```

If the first variable lets go of 1, its count becomes 0. So 1 disappears, and with it its reference to 2. Then 2 disappears as
well. But 3 stays: 4 still needs it, and its count is 1 now.

### Your task

Write `release`. One reference to the object `number` has disappeared. Reduce its count. If it becomes 0, remove the object
from `memory`, and release everything that it refers to.
