// check-pass
#![feature(explicit_ignored_bindings)]

fn main() {
    let (a, ignored) = (1, 2);
    let _ = a;

    let (ignored, b) = (1, 2);
    let _ = b;

    let ((x, ignored), y) = ((1, 2), 3);
    let _ = (x, y);

    match (1, 2) {
        (ignored, 2) => {}
        _ => {}
    }
}

