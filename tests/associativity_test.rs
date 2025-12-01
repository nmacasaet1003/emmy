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
            assert_eq!(add(add(a, b), c), add(a, add(b, c)));
        })
}