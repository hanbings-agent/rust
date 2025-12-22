#![feature(impl_shards)]
#![allow(incomplete_features)]

trait A {
    fn a(&self);
}

struct B;

impl A for B fn a(&self) {}
impl A for B fn a(&self) {}
//~^ ERROR duplicate definitions with name `a`

fn main() {}

