Everything has to be delivered within a given number of days, and a smaller truck is cheaper. What is the
smallest truck that is fast enough?

With `days_needed`, you can check a single truck. Write down the result for each size:

```text
weights:     3   2   2   4   1   4        at most 3 days

capacity:    4    5    6    7    8    9    ...   16
days:        5    4    3    3    3    2    ...    1
enough?      no   no   yes  yes  yes  yes  ...   yes
                       ↑
                       the smallest one
```

First there are only "no"s, and then only "yes"s, because a larger truck is never slower. That is like a
**sorted array**: you can search for the first "yes" with a **binary search**. There is no array here, and
you do not need one. You calculate an element when you look at it.

### Your task

Write `smallest_truck`. It returns the smallest capacity with which all packages are delivered within
`days` days. There is at least one package. `days_needed` is provided.

Between which two numbers must the answer be? Remember that each package has to fit into the truck.

### Cost

O(n log s), where s is the weight of all packages together. If they weigh a million kilograms, 20 checks
are enough. Trying one capacity after the other could take a million.

### You will meet this again

This is called **binary search on the answer**. Look for it whenever a question begins with "what is the
smallest ... that is enough", and checking one answer is easy: the slowest speed that is still in time, the
smallest budget, or the fewest servers.
