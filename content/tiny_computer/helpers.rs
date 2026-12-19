/// Creates a computer in the middle of its work.
fn computer_with(memory: &[i64], value: i64, position: usize) -> Computer {
    let mut result = Computer::new(memory);
    result.value = value;
    result.position = position;
    result
}
