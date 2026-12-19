impl Computer {
    /// Returns the position of the instruction after this one.
    fn next_position(&self, name: &str, number: usize) -> usize {
        //: begin
        match name {
            "jump" => number,
            "jump_if_zero" if self.value == 0 => number,
            _ => self.position + 1,
        }
        //: end
    }
}
