Money goes from one bank to another one. Each bank has its own database, and both must do their part, or neither. But one of them can fail at any moment.

The **two-phase commit** asks first:

```text
1. prepare     "Can you do it, no matter what happens?"
               bank A: yes       bank B: yes
2. commit      "Then do it now."
```

Who answers "yes" writes that into its log first. So it can keep the promise even after a crash. If somebody says no, or does not answer in time, all of
them are told to abort.

### Your task

Write `outcome`. The answers are `"yes"`, `"no"`, or `None` if nobody has answered. Return `"commit"` or `"abort"`.

### The weak point

What if the computer that asks fails after the first phase? Everybody has promised, and nobody knows what to do. They have to wait, with all their locks.
How several computers find a new leader is part of the topic Many computers.
