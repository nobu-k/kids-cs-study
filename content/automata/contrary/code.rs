/// A program that does the opposite of what `halts` says about it.
struct Contrary {
    /// Gets a program and returns true if it thinks that it stops.
    halts: fn(&Contrary) -> bool,
}

impl Contrary {
    /// Returns "stops" or "runs forever".
    fn run(&self) -> &'static str {
        //: begin
        if (self.halts)(self) {
            "runs forever"
        } else {
            "stops"
        }
        //: end
    }
}
