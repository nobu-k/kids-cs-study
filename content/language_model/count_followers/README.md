Programs that write texts, like the assistants that you know, always answer the same small question: **which word comes next?** They add this word, and ask again.

How can a program know that? It reads a text, and counts which word follows which:

```text
the fox likes the river . the fox sleeps .

the     ->  fox: 2, river: 1
fox     ->  likes: 1, sleeps: 1
likes   ->  the: 1
```

### Your task

Write `count_followers`. For each word, it returns a dictionary with the words that follow it, and how often.

In this chapter, the text is a small story about a fox, a bear and an owl. You find it in the folded code.
