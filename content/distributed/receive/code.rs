/// Returns the counter after receiving a message with this time.
fn receive(own: u32, message: u32) -> u32 {
    //: begin
    own.max(message) + 1
    //: end
}
