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
            assert_eq!(max(max(a, b), c), max(a, max(b, c)));
        })
}