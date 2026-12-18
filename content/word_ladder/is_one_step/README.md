Turn `cold` into `warm`. In each step, change exactly one letter, and every step must be a word from
a given list. The writer Lewis Carroll invented this puzzle:

```text
cold  ->  cord  ->  card  ->  ward  ->  warm
```

### The plan

Before you write code for a puzzle, answer three questions:

1. **Model:** Where is the graph? There are no places and no roads, but there are *words*, and
   *steps* from one word to another. So every word is a node, and two words are connected by an edge
   if they differ in exactly one letter. A ladder is a path in this graph.
2. **Data structure:** How do you find the neighbors of a word quickly? Comparing it with all other
   words takes a long time if the list is long. A **hash map** will do much better.
3. **Algorithm:** We want the ladder with the fewest steps, and all steps count the same. That is a
   case for **breadth-first search**, as in the maze.

Do you see that this is nearly the same puzzle as the maze? Only the model shows it.

Each section solves one small part, and the last one puts the parts together. You do not need your
own code from the earlier sections: answers to them are provided. They are folded, so you can try it
yourself first.

### Your task

Write `is_one_step`. It returns whether two words are connected: they have the same length and
differ in exactly one letter. A word is not connected with itself.

### Cost

O(k) for words with k letters.
