### The problem

A company has a list of meetings, each with a start and an end (in hours). Two meetings at the same
time need different rooms. How many rooms are necessary?

```text
hour     8   9   10  11  12  13  14
         [ A     )   [ C )
             [ B         )
                     [ D         )
```

Here, A is from 8 to 10, B from 9 to 12, C from 11 to 12, and D from 11 to 14. Between 11 and 12,
there are three meetings at the same time, so 3 rooms are necessary.

When a meeting ends at 12, another one can begin in this room at 12.

### Your task

Write `rooms_needed`. It gets a list of pairs (start, end), in no particular order, and returns the
number of rooms. A meeting always ends after its start.

It is a large company: the last test has thousands of meetings.

<details>
<summary>Why this tool? (Read this after you have solved it.)</summary>

**Sorting** and a **heap**. Sorted by their start, the meetings come in the order in which they
happen. Then only one room matters at any time: the one that becomes free first. That is the question
that a heap answers. Together it takes O(n log n).

There is a shorter solution without a heap: sort all starts and all ends separately. Walk through both
lists at the same time, count 1 up for a start and 1 down for an end, and remember the largest number.

Comparing each meeting with every other one takes O(n²).

</details>
