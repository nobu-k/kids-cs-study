For `teh`, there are many similar words: `the`, `ten`, `tea`, `eh`, `tech`. Nobody wants to read all
of them. Which ones should come first?

1. The words with the **smallest distance**.
2. Among words with the same distance, the **more common** one. If somebody types `yuo`, they
   probably mean `you` and not `duo`.

`ranks` tells you how common a word is. The most common word of the language has the rank 0, the
next one 1, and so on.

### Your task

Write `suggest`. It returns at most three words with a distance of at most 2, the best one first.
