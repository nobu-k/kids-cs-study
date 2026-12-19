Data travels as electricity, light or radio waves, and on its way, a bit can flip. How does the receiver notice that? The
sender calculates a small number from the message, the **checksum**, and sends it along:

```text
message       72  105  33        sum 210
checksum      210                the sum, if necessary without the part above 255
```

The receiver calculates it again. If the result is different, something went wrong, and the message is thrown away.

### Your task

Write `checksum`. It adds up all bytes of the message. The result has to be a byte itself, so take the remainder of a
division by 256.
