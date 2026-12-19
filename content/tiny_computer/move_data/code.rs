impl Computer {
    /// Executes "set", "load", "store" and "print".
    fn move_data(&mut self, name: &str, number: usize) {
        //: begin
        match name {
            "set" => self.value = number as i64,
            "load" => self.value = self.memory[number],
            "store" => self.memory[number] = self.value,
            "print" => self.output.push(self.value),
            _ => {}
        }
        //: end
    }
}
