You have written a program that finds photos that were saved twice. It compares each photo with all the others, like
`has_duplicates`. Now you want to use it for all 64,000 photos of your family. Will it take a minute, an hour, or a
week?

You can find out **before** you start it. Try it with 1,000 photos, and then with twice as many:

```text
1,000 photos       1 second      measured
2,000 photos       4 seconds     measured: 4 times as long

4,000 photos      16 seconds     calculated: 4 times as long again
8,000 photos      64 seconds     calculated: and again
...
```

Each time the number of photos doubles, the time grows by the **same factor**. It is 4 here, because the program is
O(n²). For a program with O(n), it would be 2. So two short tries are enough, and you can calculate the rest.

### Your task

Write `waiting_time`. It gets the two times that you have measured, and returns how many seconds the program
needs for `photos`. Begin with 1,000 photos, and double them until you get there: `photos` is always 1,000, 2,000,
4,000, 8,000 and so on.

Then press **Measure**, and see whether your prediction comes true.

### The factor tells you the O

Here are three programs. All of them take 1 second for 1,000 photos, so a small test does not show any
difference:

| with twice as many photos | cost | 64,000 photos | a million photos |
|---|---|---|---|
| the same time | O(1) | 1 second | 1 second |
| 2 times as long | O(n) | about a minute | 17 minutes |
| 4 times as long | O(n²) | more than an hour | **12 days** |

That is why this course tells you the cost of every program. It says whether the program can still be used when
there is a lot of data.

Measured times are never exact. If the factor is 3.9 or 4.2, it is O(n²), too. For O(log n), the factor is just
above 1, and it gets smaller each time.

### All costs at a glance

| cost | steps for 1,000 elements | steps for a million |
|---|---|---|
| O(1) | 1 | 1 |
| O(log n) | 10 | 20 |
| O(n) | 1,000 | 1,000,000 |
| O(n log n) | 10,000 | 20,000,000 |
| O(n²) | 1,000,000 | 1,000,000,000,000 |
| O(2ⁿ) | a number with 302 digits | hopeless |

O(n log n) is what good sorting methods take, and O(2ⁿ) is the topic of the next section.

Usually, we ask for the **worst case**: how many steps are there if the data is as bad as possible?
