The digit sum of 4825 is 4 + 8 + 2 + 5 = 19. You could write a loop. But look at the problem like
this:

> The digit sum of 4825 is the digit sum of **482**, plus 5.

The digit sum of 482 is the **same problem** with a smaller number. So the function can call itself to
solve it. This is called **recursion**. It needs two things:

1. **A case that is easy.** The digit sum of a number with one digit is the number itself. Here, the
   function returns without another call.
2. **A step towards it.** Each call gets a number with one digit less, so the easy case comes sooner or
   later.

```text
digit_sum(4825)
    digit_sum(482)
        digit_sum(48)
            digit_sum(4)  =  4
        = 4 + 8  =  12
    = 12 + 2  =  14
= 14 + 5  =  19
```

### Your task

Write `digit_sum` without a loop. `n % 10` is the last digit of n. `n // 10` in Python and `n / 10` in
Rust are all the other digits.

### How to think about it

Do not follow all the calls in your head. Ask only two questions: is the easy case right? And **if**
the call for the smaller number returns the right result, is mine right, too? If both answers are yes,
the function is correct for all numbers.

When you want to see the calls anyway, press **Step through**. Each call has its own `n`, and they wait
for each other.

### Cost

Each call removes one digit, so there are as many calls as digits. All of them wait at the same time,
and each needs some memory. Python stops a program with more than about 1000 calls inside each other.
