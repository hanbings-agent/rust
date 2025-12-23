//@ check-pass

fn main() {
    let (a, r#ignored) = (1, 2);
    let _ = (a, r#ignored);
}

