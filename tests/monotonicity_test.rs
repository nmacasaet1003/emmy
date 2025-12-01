use migrate_bolero::*;

fn main() {
    monotonicity_test();
}

#[cfg_attr(kani, kani::proof)]
fn monotonicity_test() {
    bolero::check!()
        .with_type::<(i32, i32)>()
        .cloned()
        .for_each(|(a, b)| {
            assert!(weird_addition(a, b) >= a || weird_addition(a, b) <= b);
        })
}