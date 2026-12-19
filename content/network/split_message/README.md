Whatever you send, a photo or a film, is divided into small **packets** with about 1500 bytes. So many computers can share one
wire, and after a mistake, only a small piece has to be sent again.

Each packet contains a **number**. You will soon see why:

```text
"Hello, world!"  with a size of 5      (0, "Hello")  (1, ", wor")  (2, "ld!")
```

### Your task

Write `split_message`. It returns the packets as pairs of a number and a part of the text. Only the last one may be shorter
than `size`.
