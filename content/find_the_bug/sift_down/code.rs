/// Moves the number at index `i` down until no child is smaller.
fn sift_down(heap: &mut [i64], mut i: usize) {
    //: bug
    loop {
        let left = 2 * i + 1;
        let right = 2 * i + 2;
        let smallest = if left < heap.len() && heap[left] < heap[i] {
            left
        } else if right < heap.len() && heap[right] < heap[i] {
            right
        } else {
            return;
        };
        heap.swap(i, smallest);
        i = smallest;
    }
    //: begin
    loop {
        let left = 2 * i + 1;
        let right = 2 * i + 2;
        let mut smallest = i;
        if left < heap.len() && heap[left] < heap[smallest] {
            smallest = left;
        }
        if right < heap.len() && heap[right] < heap[smallest] {
            smallest = right;
        }
        if smallest == i {
            return;
        }
        heap.swap(i, smallest);
        i = smallest;
    }
    //: end
}
