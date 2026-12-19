In a search tree, everything on the left of a node is smaller, and everything on the right is
larger. `is_search_tree` checks this. Its answer is sometimes True although the tree is wrong.

### The method: look for a counterexample

Think like a lawyer who has to prove that the function is wrong. Which tree would fool it? Draw a
tree that breaks the rule, but in which each node **looks** right to its direct neighbors:

```text
          5
         / \
        3   8            Where could you hide a 4, so that nobody
           / \           notices it who only looks at a node and
          ?   9          its children?
```

### Your task

Read the description of the parameters `low` and `high`. Then follow the function for your tree.
Find the mistake and correct it.
