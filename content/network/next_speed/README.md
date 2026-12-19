How large should the window be? If everybody sends as fast as possible, the network is full, and packets are lost. But nobody
tells the senders how much room there is. They have to find out on their own, with a simple rule:

- As long as everything arrives, become a little **faster**: add 1.
- If a packet was lost, the network is full. Become much **slower**: half of the speed, but at least 1.

This rule, used by billions of devices, keeps the internet alive.

### Your task

Write `next_speed`. It returns the new speed. Use whole numbers, so half of 5 is 2.

The first test shows two senders in a network with room for 40 packets. The second one begins much later. Look how they find
a fair share without talking to each other.
