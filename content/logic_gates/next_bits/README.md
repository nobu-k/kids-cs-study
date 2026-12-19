So far, a circuit forgets its inputs at once. How can it remember something? With a trick: connect the output to its own
input. Then the old value goes around in a circle, until somebody writes a new one.

```text
        +-------------------------+
        |                         |
        +--> [        ]           |
  new -----> [ choose ] --> stored value -->
write -----> [        ]
```

A clock tells all circuits when the next round begins, some billion times per second. A group of such bits is called a
**register**.

### Your task

Write `next_bits`. It gets the stored bits, the new ones, and `write`, and returns the bits that are stored in the next
round: the new ones if `write` is 1, and the old ones otherwise.

With an adder and registers, you have the main parts of a processor. The next chapter puts them to work.
