A tour leads to some places and back to the start. Which order makes it **as short as possible**?
The program below tries all orders, so its result is perfect.

### First, watch it

Press **Run**. The last test has 40 places. Press **Stop** when you give up.

### What has happened?

After the start, there are 39 possibilities for the next place, then 38, then 37, and so on. That
makes **39!** orders, a number with 47 digits. *O(n!)* is even worse than O(2ⁿ).

### The idea that helps

Nobody knows a fast algorithm for the perfect tour. But if it may be a bit longer, there is a simple
rule: **always go to the nearest place that you have not visited yet.** Such a rule is called a
*heuristic*.

### Your task

Write `short_tour` with this rule. It returns the numbers of the places in the order of the tour,
beginning with place 0. `distance` and `tour_length` are provided. The test accepts tours that are
up to half as long again as the best one that is known.

### This time, nobody can save it

This is the famous **travelling salesperson problem**. For almost a hundred years, nobody has found a fast
algorithm that always returns the shortest tour, and most experts believe that there is none. Timetables, packing
and planning have the same difficulty. **Recognize** such problems, so that you do not look for a perfect and
fast solution for weeks.

### Cost

O(n²): for each step, look at all places that are left. For the 40 places, this rule finds a tour with a length of
623. The best one that is known has 541. So your tour is 15 % longer, but you have it at once.
