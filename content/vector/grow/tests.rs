fn test_grow_doubles_the_capacity() {
    let mut v: Vector<i32> = Vector::new();
    v.grow();
    check_equal("the capacity", v.buffer.len(), 8);
    v.grow();
    check_equal("the capacity", v.buffer.len(), 16);
}

fn test_grow_keeps_the_elements() {
    let mut v = vector_of(&[7, 2, 9, 5]);
    v.grow();
    check_equal("v.len()", v.len(), 4);
    check_equal("the elements", elements(&v), vec![7, 2, 9, 5]);
    check_free_slots(&v);
}

fn test_grow_when_some_slots_are_empty() {
    let mut v = vector_of(&[7, 2]);
    v.grow();
    check_equal("the capacity", v.buffer.len(), 8);
    check_equal("the elements", elements(&v), vec![7, 2]);
}

fn test_push_grows_the_vector() {
    let numbers: Vec<usize> = (0..1000).collect();
    let v = vector_of(&numbers);
    check_equal("v.len()", v.len(), 1000);
    for i in 0..1000 {
        check_equal(&format!("v[{i}]"), v[i], i);
    }
    check_equal("the capacity", v.buffer.len(), 1024);
}

fn main() {
    run_tests![
        test_grow_doubles_the_capacity,
        test_grow_keeps_the_elements,
        test_grow_when_some_slots_are_empty,
        test_push_grows_the_vector,
    ];
}
