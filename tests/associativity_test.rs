use migrate_bolero::*;

fn main() {
    associativity_test();
}

#[cfg_attr(kani, kani::proof)]
fn associativity_test() {
    bolero::check!()
        .with_type::<(i32, i32, i32)>()
        .cloned()
        .for_each(|(a, b, c)| {
            assert_eq!(weird_addition(weird_addition(a, b), c), weird_addition(a, weird_addition(b, c)));
        })
}