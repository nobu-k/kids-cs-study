A bank transfers money from one account to another. Each account has a lock, and for a transfer, you need both. If somebody
sends money from account 0 to 1, and somebody else from 1 to 0 at the same time, there can be a deadlock.

There is a beautiful solution: all threads take the locks **in the same order**, for example the one with the smaller
number first.

### Your task

Write `transfer_steps`. It returns the four steps of a transfer between two accounts, in an order that prevents deadlocks:
lock both, then unlock both. (The steps that move the money are left out.)

The last test tries two opposite transfers in all possible orders.
