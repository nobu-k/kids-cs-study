impl Computer {
    /// Executes the next instruction of the program. Returns false for "stop".
    fn step(&mut self, program: &[Instruction]) -> bool {
        //: begin
        let (name, number) = program[self.position];
        if name == "stop" {
            return false;
        }
        self.move_data(name, number);
        self.calculate(name, number);
        self.position = self.next_position(name, number);
        true
        //: end
    }
}
