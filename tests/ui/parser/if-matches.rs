//@ check-pass

fn main() {
    let opt = Some(1);

    // New "natural" matching syntax (sugar for `if let Some(x) = opt { .. }`).
    if opt matches Some(x) {
        let _ = x + 1;
    } else {
        unreachable!();
    }

    // Still allowed: `matches` as an identifier.
    let matches = true;
    if matches {
        let _ = 0;
    }
}

