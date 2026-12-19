//: include ../shared/check_close.rs

/// The rows of a canvas as texts.
fn rows_of(canvas: &Canvas) -> Vec<String> {
    canvas.iter().map(|row| row.iter().collect()).collect()
}
