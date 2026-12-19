Turn `cold` into `warm`. In each step, change exactly one letter, and every step must be a word from
a given list. The writer Lewis Carroll invented this puzzle:

```text
cold  ->  cord  ->  card  ->  ward  ->  warm
```

### The plan

Three questions come before the code:

1. **Model:** Every word is a node, and two words are connected by an edge if they differ in exactly
   one letter. A ladder is a path in this graph.
2. **Data structure:** Comparing a word with all others takes long. A **hash map** finds its
   neighbors faster.
3. **Algorithm:** We want the ladder with the fewest steps, and all steps count the same. That is a
   case for **breadth-first search**, as in the maze.

Do you see that this is nearly the same puzzle as the maze? Only the model shows it.

### Your task

Write `is_one_step`. It returns whether two words are connected: they have the same length and
differ in exactly one letter. A word is not connected with itself.

### Cost

O(k) for words with k letters.
