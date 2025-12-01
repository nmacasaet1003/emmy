use migrate_bolero::*;

fn main() {
    monotonically_decreasing_test();
}

#[cfg_attr(kani, kani::proof)]
fn monotonically_decreasing_test() {
    bolero::check!()
        .with_type::<(i32, i32)>()
        .cloned()
        .for_each(|(a, b)| {
            assert!(max(a, b) <= a);
        })
}