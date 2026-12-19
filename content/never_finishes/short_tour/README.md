Someone has to deliver letters to some places and come back at the end. In which order should they go, so that
the tour is **as short as possible**?

The program below tries all orders, and keeps the best one. The result is perfect.

### First, watch it

Press **Run**. The last test has 40 places. How long will it take? Compare the numbers with the other
sections of this chapter, and then press **Stop**.

### What has happened?

After the start, there are 39 possibilities for the first place, 38 for the second, 37 for the third, and so
on. That makes 39 · 38 · 37 · … · 1 orders, which is written **39!** This number has 47 digits. *O(n!)* is even
worse than O(2ⁿ): here, one more place makes it 40 times as much work.

### This time, nobody can save it

This is the famous **travelling salesperson problem**. People have looked for a fast algorithm for almost a
hundred years, and nobody has found one that always returns the shortest tour. Most experts believe that there
is none. Whoever finds one, or proves that it is impossible, wins a million dollars: this is the question
"P = NP?".

There are many such problems: timetables, packing, planning the work in a factory. You should **recognize** them,
so that you do not look for a perfect and fast solution for weeks.

### The idea that helps

Does the tour have to be perfect? If it may be a bit longer, there is a simple rule: **always go to the nearest
place that you have not visited yet.** Such a rule is called a *heuristic*.

### Your task

Write `short_tour` with this rule. It returns the numbers of the places in the order of the tour, beginning with
place 0. `distance` and `tour_length` are provided. The test accepts tours that are up to half as long again as the
best one that is known.

### Cost

O(n²): for each step, look at all places that are left. For the 40 places, this rule finds a tour with a length of
623. The best one that is known has 541. So your tour is 15 % longer, but you have it at once.

A few simple improvements bring it even closer, for example to turn a part of the tour around whenever that makes it
shorter.
