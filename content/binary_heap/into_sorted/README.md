A heap hands out its elements in ascending order, so it can sort. This is called **heapsort**:

```text
heap                    result
[ 1 | 3 | 2 | 7 ]
[ 2 | 3 | 7 ]           1
[ 3 | 7 ]               1, 2
[ 7 ]                   1, 2, 3
[ ]                     1, 2, 3, 7
```

### Your task

Write `into_sorted`. It returns all elements in ascending order. The heap is empty afterwards.

### Cost

O(n log n), because `pop` takes O(log n) and is called n times. This is guaranteed, no matter in
which order the elements were added.

### Without a second list

The result needs as much memory as the heap. But look at the table again: whenever the result gets
one element longer, the heap gets one shorter. So both fit into a single array. `pop` moves the last
element to the top, and the place that becomes free at the end is where the smallest element can go.
At the end, the array is sorted in descending order. With the *largest* element at the top, it would
be ascending, and this is what heapsort usually does.

Rust `sort_unstable` and C++ `std::sort` begin with quicksort and switch to heapsort if the splits
are too uneven. That is how they avoid the worst case of quicksort.

### In standard libraries

Rust `BinaryHeap::into_sorted_vec` · C++ `std::sort_heap`
