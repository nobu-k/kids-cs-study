impl Computer {
    /// Executes "add" and "subtract".
    fn calculate(&mut self, name: &str, number: usize) {
        //: begin
        match name {
            "add" => self.value += self.memory[number],
            "subtract" => self.value -= self.memory[number],
            _ => {}
        }
        //: end
    }
}
