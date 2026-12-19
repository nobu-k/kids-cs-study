impl Computer {
    /// Runs the program. Returns false if it has not stopped after `limit` steps.
    fn run(&mut self, program: &[Instruction], limit: usize) -> bool {
        //: begin
        for _ in 0..limit {
            if !self.step(program) {
                return true;
            }
        }
        false
        //: end
    }
}
