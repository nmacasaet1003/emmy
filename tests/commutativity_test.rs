use migrate_bolero::*;

fn main() {
    commutativity_test();
}

#[cfg_attr(kani, kani::proof)]
fn commutativity_test() {
    bolero::check!()
        .with_type::<(i32, i32)>()
        .cloned()
        .for_each(|(a, b)| {
            assert_eq!(weird_addition(a, b), weird_addition(b, a));
        })
}