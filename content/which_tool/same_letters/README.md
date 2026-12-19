### The problem

Some words consist of exactly the same letters, for example `listen` and `silent`. You have a long
list of words and want to put those that belong together into groups:

```text
words:    listen  act  silent  dog  cat  enlist

groups:   listen silent enlist  |  act cat  |  dog
```

### Your task

Write `same_letters`. It returns a list of groups, and each group is a list of words. The groups are
in the order of their first words, and the words of a group are in their original order.

All letters are lowercase. The last test has thousands of words.

<details>
<summary>Why this tool? (Read this after you have solved it.)</summary>

A **hash map**. The trick is to find a **key** that is the same for all words of a group, and
different for all others. Here, the sorted letters are such a key. Then nothing has to be compared:
each word finds its group on its own.

The sorting takes O(k log k) for a word with k letters. Counting how often each letter occurs would be
a key as well, and takes only O(k).

You have met this idea in the topic Word ladder: the patterns with a gap are keys, too.

</details>
