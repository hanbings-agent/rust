//@ check-pass
#![feature(impl_shards)]
#![allow(incomplete_features)]

trait A {
    fn a(&self) -> i32;
    fn b(&self) -> i32 {
        0
    }
}

struct B;

impl A for B fn a(&self) -> i32 {
    1
}
impl A for B fn b(&self) -> i32 {
    2
}

fn main() {
    let x = B;
    assert_eq!(<B as A>::a(&x), 1);
    assert_eq!(<B as A>::b(&x), 2);
}

