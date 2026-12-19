The nearest neighbor also works for pictures. A picture of a digit consists of 35 cells. So it is a point with 35 numbers instead of two, and the distance
between two pictures is the number of **cells that are different**.

```text
.###.      .###.
#...#      #..##
..... ->   #...#          3 cells are different from the 8,
.###.      .###.          and more from all other digits
#...#      #...#
#...#      #...#
.###.      .###.
```

### Your task

Write `recognize`. `DIGITS` contains the ten known pictures, each as a text with 35 characters. Return the digit that is most similar to the given picture.

The first test shows digits with random mistakes. Can you read them all yourself?
