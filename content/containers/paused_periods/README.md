A container must not take the whole processor. So it gets a **quota**: for example 50 milliseconds in each period of 100. If it needs more, it is paused until the next period, even if the processor has nothing else
to do:

```text
quota 50         period 0    period 1    period 2    period 3
new work         80          10          0           60
to do            80          30 + 10     0           60
done             50 pause    40          0           50 pause
left             30          0           0           10
```

### Your task

Write `paused_periods`. `work` is the new work of each period. Return in how many of these periods the container was paused, because there was more to do than the quota allows.

### A common surprise

The average is far below the quota, and still a website answers slowly now and then: exactly when many people come at once. The average hides it.
