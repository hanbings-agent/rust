//@ run-pass
//@ edition: 2024

fn main() {
    let a = Some(1);
    let b: Option<i32> = None;

    // Basic: multiple `let` conditions chained with `, let ...`.
    let mut hit = false;
    if let Some(x) = a, let None = b {
        hit = true;
        assert_eq!(x, 1);
    }
    assert!(hit);

    // Short-circuit: the second `let` must not be evaluated if the first fails.
    let mut side_effect = 0;
    let c: Option<i32> = None;
    let d = Some(2);
    if let Some(_x) = c, let Some(_y) = { side_effect += 1; d } {
        unreachable!("first `let` fails, so the second must not run");
    }
    assert_eq!(side_effect, 0);

    // Mix a boolean with `, let ...` in a `while` condition.
    let mut counter = 0;
    while counter < 1, let Some(y) = a {
        assert_eq!(y, 1);
        counter += 1;
    }
    assert_eq!(counter, 1);
}

