//@ check-pass

#![feature(map_literals)]

use std::collections::{BTreeMap, HashMap};

fn main() {
    let map: HashMap<&str, i32> = { "a", 25, "b", 24, "c", 12 };
    assert_eq!(map.get("a"), Some(&25));
    assert_eq!(map.get("b"), Some(&24));
    assert_eq!(map.get("c"), Some(&12));

    let bmap: BTreeMap<i32, i32> = { 1, 10, 2, 20, 3, 30, };
    assert_eq!(bmap.get(&1), Some(&10));
    assert_eq!(bmap.get(&2), Some(&20));
    assert_eq!(bmap.get(&3), Some(&30));
}

