Each packet finds its own way through the network. So they can arrive in a **different order**. Some are **lost**, and others
arrive **twice**. The numbers help:

```text
(2, "ld!")  (0, "Hello")  (0, "Hello")  (1, ", wor")     ->    "Hello, world!"
(2, "ld!")  (0, "Hello")                                 ->    number 1 is missing
```

### Your task

Write `join_packets`. `count` is the number of packets that the message consists of. Return the message, or `None` if a packet is
missing.
