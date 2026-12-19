You have a program, but you do not know its cost. There is a simple experiment: run it with n
elements and with 2n, and count the steps. The last sections have shown what happens:

| cost | name | steps for 2n, compared to n |
|---|---|---|
| O(1) | constant | the same |
| O(log n) | logarithmic | only a few more |
| O(n) | linear | 2 times as many |
| O(n²) | quadratic | 4 times as many |

In reality, the numbers are not exact. For example, 4,950 steps become 19,900, which is 4.02 times as
many. So your function needs to tolerate this:

- equal numbers mean O(1);
- a factor below 1.5 means O(log n);
- a factor below 3 means O(n);
- everything else is O(n²).

### Your task

Write `growth`. It gets the number of steps for n elements and for 2n elements, and returns the cost
as a text: `O(1)`, `O(log n)`, `O(n)` or `O(n²)`.

### Why this matters

This table shows the number of steps. A computer manages about a billion simple steps per second:

| cost | n = 10 | n = 1,000 | n = 1,000,000 |
|---|---|---|---|
| O(1) | 1 | 1 | 1 |
| O(log n) | 3 | 10 | 20 |
| O(n) | 10 | 1,000 | 1,000,000 |
| O(n log n) | 33 | 10,000 | 20,000,000 |
| O(n²) | 100 | 1,000,000 | 1,000,000,000,000 (17 minutes) |
| O(2ⁿ) | 1,024 | a number with 302 digits | hopeless |

O(n log n) is what good sorting methods take. O(2ⁿ) is called *exponential*: one more element doubles
the work. In the next section, you will see what "hopeless" means.

Most of the time, we ask for the **worst case**: how many steps are there if the data is as bad as
possible? When something else is meant, such as the average, the text says so.
