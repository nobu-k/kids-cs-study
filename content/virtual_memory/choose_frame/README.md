When the memory is full, a page has to go. The best choice is the one that nobody has used for the longest time. But for an exact order, something would have to be
written for each access, billions of times per second.

So the processor sets only **one bit** per page: "used". The operating system looks at the pages in a circle, with a hand like that of a clock:

```text
        frame 0: used
frame 3: not       frame 1: used  <--- hand
        frame 2: not

frame 1 has been used:   clear the bit, a second chance
frame 2 has not:         this one has to go
```

Pages that are used again and again get their bit back before the hand returns.

### Your task

Write `choose_frame`. It returns the index of the frame that has to go, and the bits afterwards. If all bits are set, the hand goes around once, and takes the one where
it began.
