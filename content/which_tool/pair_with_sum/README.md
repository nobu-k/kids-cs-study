### The problem

You have a voucher for a shop. It has to be spent at once, and on exactly **two** things. You do not
want to lose a cent, so their prices have to add up to the amount of the voucher:

```text
prices:  12  40  18  25  7  32          voucher: 50

18 + 32 = 50
```

### Your task

Write `pair_with_sum`. It returns the two prices, the smaller one first. If there is no such pair,
it returns `None`. If there are several, any of them is fine.

The shop has a lot to offer: the last test has thousands of prices, and wants an answer within a
second.

<details>
<summary>Why this tool? (Read this after you have solved it.)</summary>

A **hash set**. With two loops you compare every price with every other one: O(n²). But for each
price there is only one partner that fits, so you do not have to look for it. You can ask for it.
That makes a single pass: O(n).

Another good way is to **sort** the prices and then to walk from both ends towards the middle. If the
sum is too small, go on at the small end, otherwise at the large one. That takes O(n log n), but no
additional memory.

</details>
