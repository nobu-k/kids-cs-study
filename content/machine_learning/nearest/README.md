Is this animal a cat or a dog? Nobody can write down exact rules for it. But you can show the computer many **examples** with the right answer, and let it
decide on its own. This is **machine learning**.

The simplest idea: new things are like the most similar known thing. Here, an example is a point with two numbers, such as the size and the weight, and a
label: `"r"` or `"b"` (red or blue).

```text
r . . . .
. r . ? b        the nearest example is a b, so the answer is b
. . . . .
```

### Your task

Write `nearest`. It returns the label of the example that is closest to the point.

The first test shows the answer for every possible point.
