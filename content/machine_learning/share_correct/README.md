How good is the program? Count how many of its answers are right. But be careful: if you ask for the examples that it has already seen, the nearest
neighbor is the example itself. The result is 100 %, and says nothing.

So some examples are put aside, and never shown to the program while it learns. They are the **exam**.

### Your task

Write `share_correct`. It compares the answers with the right labels, and returns the share that is correct, from 0 to 1.

The first test prints the results for examples that were learned, and for new ones.
