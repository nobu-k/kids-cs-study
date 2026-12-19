The programs in this chapter are hopeless for large inputs. Would a faster computer help? Calculate it!

A computer manages about a billion simple steps per second. If you know how many steps an algorithm takes for
n elements, you can ask: **what is the largest n that it can handle within a second?**

```text
n² steps, and a limit of 100 steps:

n        1    2    3    4   ...    9    10    11
steps    1    4    9   16   ...   81   100   121
                                       ↑
                                       the largest size is 10
```

### Your task

Write `largest_size`. It gets a function and a limit. `steps_for(n)` returns the number of steps for n elements,
and it never gets smaller when n grows. Return the largest n with at most `limit` steps, or 0 if even one element
is too much.

### What comes out

The tests ask your function for a normal computer, and for one that is **1,000 times faster**:

| cost | a billion steps | 1,000 times as many |
|---|---|---|
| O(n) | 1,000,000,000 | 1,000,000,000,000 |
| O(n²) | 31,622 | 1,000,000 |
| O(2ⁿ) | 29 | **39** |
| O(n!) | 12 | **14** |

(The tests leave out O(n). Your function tries one size after the other, so it would count to a trillion. That
is too slow as well!)

For an algorithm with O(n), the new computer handles 1,000 times as much. For O(2ⁿ), it handles **ten elements
more**. And for O(n!), where all orders are tried, it is just two.

So if a program is too slow, look at its cost first. A faster computer, another programming language or
a clever trick in one line make it 2, 10 or 100 times faster. That is welcome if it is nearly fast enough.
It does not help if it needs 30,000 years.

### A rule of thumb

Before you write a program, estimate its steps for the largest input that you expect:

| steps | in Rust | in Python |
|---|---|---|
| 10 million | a moment | about a second |
| a billion | about a second | a minute or two |
| a trillion | about 17 minutes | about a day |
| much more | find another algorithm | find another algorithm |
