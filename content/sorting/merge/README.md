Two lists that are sorted already can be combined quickly. Look at the first number of each list.
The smaller one is the smallest of all, so it comes first in the result. Then look at the first
numbers of what is left, and so on.

```text
left          right          result
2, 7, 9       1, 5, 8
2, 7, 9       5, 8           1
7, 9          5, 8           1, 2
7, 9          8              1, 2, 5
9             8              1, 2, 5, 7
9                            1, 2, 5, 7, 8
                             1, 2, 5, 7, 8, 9
```

### Your task

Write `merge`. It returns a new list with all numbers of `left` and `right`. Do not remove numbers
from the two lists, because removing the first element of a list is slow. The index `i` remembers how far you
have come in `left`, and `j` the same for `right`.

At some point one list is used up. What can you do with the rest of the other one?

### Equal numbers

If the two numbers are equal, take the one from `left`. With plain numbers nobody sees a difference.
But if you sort, for example, people by their age, those with the same age stay in the order in
which they were. Such a method is called *stable*. A later section needs this property.

### Cost

Each step takes over one number, so merging takes O(n) for n numbers in total.
