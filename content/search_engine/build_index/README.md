Looking through all texts for each question would take hours. So the work is done **before** anybody asks. An **inverted index** knows for each word
in which texts it appears:

```text
0   the white whale            ship    1
1   the ship and the sea       the     0  1  2
2   the whale and the ship     whale   0  2
                               ...
```

Now a question needs one look into a map. The numbers are sorted, because the texts are read in order. That will be useful in the next section.

### Your task

Write `build_index`. The texts are cut into words already. Return a map from each word to the list of its texts, without repetitions.
