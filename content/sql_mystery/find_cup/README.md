It was Jaro (number 10)! But Jaro does not have the cup anymore. People in the school saw how a bag went from hand to hand. Each row of
`handover` says who gave a bag to whom, but there was more than one bag.

Follow the bag that began with Jaro. How many steps are necessary? You do not know, so this is a job for `WITH RECURSIVE`:

```text
holder:   Jaro
          the person who got the bag from Jaro
          the person who got it from that person
          ...
```

### Your task

Write the second query inside of `WITH RECURSIVE`. It finds the next person who had the bag. The program returns the names of all who had it,
and the last one still has the cup.

### Case closed

Detectives for computer crime work like this. They have log files instead of footprints, and the questions are the same: who was there, what does
not fit together, and where did it go?
