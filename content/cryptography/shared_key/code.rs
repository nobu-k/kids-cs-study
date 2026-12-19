const P: u64 = 2147483647;
const G: u64 = 7;

/// Returns the number that everybody may know.
fn public_number(secret: u64) -> u64 {
    power_mod(G, secret, P)
}

/// Returns the key that both know in the end.
fn shared_key(received: u64, secret: u64) -> u64 {
    //: begin
    power_mod(received, secret, P)
    //: end
}
