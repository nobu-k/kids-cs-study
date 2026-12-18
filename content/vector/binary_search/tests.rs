use std::cell::Cell;
use std::cmp::Ordering;

fn test_find_every_element() {
    let v = vector_of(&[1, 2, 4, 5, 7, 9, 12]);
    for i in 0..v.len() {
        let what = format!("v.binary_search(&{})", v[i]);
        check_equal(&what, v.binary_search(&v[i]), Some(i));
    }
}

fn test_find_every_element_of_an_even_number() {
    let v = vector_of(&[1, 2, 4, 5]);
    for i in 0..v.len() {
        let what = format!("v.binary_search(&{})", v[i]);
        check_equal(&what, v.binary_search(&v[i]), Some(i));
    }
}

fn test_find_one_of_equal_elements() {
    let v = vector_of(&[1, 3, 3, 3, 8]);
    let found = v.binary_search(&3);
    let is_a_three = matches!(found, Some(1..=3));
    check_equal("v.binary_search(&3) is 1, 2 or 3", is_a_three, true);
}

fn test_missing_values() {
    let v = vector_of(&[1, 2, 4, 5, 7, 9, 12]);
    for value in [0, 3, 6, 13] {
        let what = format!("v.binary_search(&{value})");
        check_equal(&what, v.binary_search(&value), None);
    }
}

fn test_search_in_an_empty_vector() {
    let v: Vector<i32> = Vector::new();
    check_equal("v.binary_search(&1)", v.binary_search(&1), None);
}

thread_local! {
    static COMPARISONS: Cell<usize> = const { Cell::new(0) };
}

/// A number that counts how often it is compared with another one.
#[derive(Clone, Eq)]
struct Counted(i32);

impl Ord for Counted {
    fn cmp(&self, other: &Self) -> Ordering {
        COMPARISONS.set(COMPARISONS.get() + 1);
        self.0.cmp(&other.0)
    }
}

impl PartialOrd for Counted {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Counted {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

fn test_search_needs_few_comparisons() {
    let numbers: Vec<Counted> = (0..1000).map(Counted).collect();
    let v = vector_of(&numbers);
    COMPARISONS.set(0);
    let found = v.binary_search(&Counted(700));
    let comparisons = COMPARISONS.get();
    check_equal("v.binary_search(&700)", found, Some(700));
    // Ten steps are enough for 1000 elements, with up to three comparisons each.
    if comparisons > 30 {
        panic!("{comparisons} comparisons are too many for 1000 elements");
    }
}

fn main() {
    run_tests![
        test_find_every_element,
        test_find_every_element_of_an_even_number,
        test_find_one_of_equal_elements,
        test_missing_values,
        test_search_in_an_empty_vector,
        test_search_needs_few_comparisons,
    ];
}
