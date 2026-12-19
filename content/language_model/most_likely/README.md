The model has counted. Now it can write: take the word that most often follows the last one, add it, and repeat.

```text
the  ->  fox  ->  likes  ->  the  ->  fox  ->  likes  ->  …
```

Oh. The model turns in a circle. The next section has a better idea.

### Your task

Write `most_likely`. It returns the word with the largest count. If there are several, return the first one of them in alphabetical order.

The last test prints what the model writes.
