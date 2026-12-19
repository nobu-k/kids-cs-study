To remove a word, it would be enough to take away the mark at its end. But then nodes could remain
that lead nowhere. If words are added and removed all the time, the trie would grow forever.

```text
words: in, tea, to            remove("tea")

       root                        root
       /  \                        /  \
      i    t                      i    t
      |   / \         --->        |     \
      n* e   o*                   n*     o*
         |
         a*
```

The nodes a and e are gone, because no other word needs them. The node t stays, because "to" needs
it.

### Algorithm

Use recursion. Go down along the letters. At the end of the word, take away the mark. On the way
**back up**, look at each child that you come from: if it is neither the end of a word nor has
children, delete it.

### Your task

`remove` is provided. It calls `remove_from` (`_remove_from` in Python), and this is the method to
write. `rest` contains the letters that are still to go. Return whether the word was there. If it
was not, the trie stays as it is.
