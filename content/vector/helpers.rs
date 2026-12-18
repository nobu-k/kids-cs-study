/// Creates a vector with the given elements.
fn vector_of<T: Clone>(values: &[T]) -> Vector<T> {
    let mut vector = Vector::new();
    for value in values {
        vector.push(value.clone());
    }
    vector
}

/// Returns a copy of the elements.
#[track_caller]
fn elements<T: Clone>(vector: &Vector<T>) -> Vec<T> {
    let mut copy = Vec::new();
    for i in 0..vector.len() {
        copy.push(vector[i].clone());
    }
    copy
}

/// Checks that the slots after the last element are empty.
#[track_caller]
fn check_free_slots<T: Clone + PartialEq + Debug>(vector: &Vector<T>) {
    for i in vector.len()..vector.buffer.len() {
        let what = format!("slot {i}, which is not in use,");
        check_equal(&what, vector.buffer[i].clone(), None);
    }
}
