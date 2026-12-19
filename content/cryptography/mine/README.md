In Bitcoin, anybody may add a block. To keep cheaters away, this is made **expensive** on purpose: you have to find a number, so
that the fingerprint of the block has a rare property. There is no trick for it. You have to try.

```text
"Ana pays Ben 5 0"      fingerprint …3936      not divisible by 1000
"Ana pays Ben 5 1"      fingerprint …8671      not divisible by 1000
...
"Ana pays Ben 5 536"    fingerprint …9000      found!
```

Here, the fingerprint must be divisible by the `difficulty`. With a difficulty of 1000, you need about 1000 attempts.

### Your task

Write `mine`. It returns the smallest number for which `link(before, ...)` is divisible by the difficulty. The text consists of the
given one, a space, and the number.
