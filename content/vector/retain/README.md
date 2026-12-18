Suppose you want to remove all odd numbers. Calling `remove` for each of them works, but every
call shifts the elements behind it: O(n²) in total. `retain` does it in a single pass. It gets
a function that says for each element whether to keep it.

The idea is to collect the elements to keep at the front. Go through all positions `i`, and
count in `kept` how many elements you have kept so far. An element to keep belongs at position
`kept`:

```text
Keep the even numbers:

[ 7 | 2 | 5 | 8 ]     i = 0, kept = 0:  7 is odd, skip it
[ 7 | 2 | 5 | 8 ]     i = 1, kept = 0:  2 is even, swap(0, 1)
[ 2 | 7 | 5 | 8 ]     i = 2, kept = 1:  5 is odd, skip it
[ 2 | 7 | 5 | 8 ]     i = 3, kept = 1:  8 is even, swap(1, 3)
[ 2 | 8 | 5 | 7 ]     done, kept = 2
```

Now the first `kept` elements are the ones to keep, in their original order. The others can be
cut off.

### Your task

Write `retain`. Earlier sections have what you need to exchange elements and to cut off the
end. Call `keep` exactly once for each element.

### In standard libraries

Rust `Vec::retain` · C++ `std::erase_if` · Python `[x for x in v if keep(x)]`, a new list
