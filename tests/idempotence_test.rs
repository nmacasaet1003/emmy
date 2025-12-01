use migrate_bolero::*;

fn main() {
    idempotence_test();
}

#[cfg_attr(kani, kani::proof)]
fn idempotence_test() {
    bolero::check!()
        .with_type::<i32>()
        .cloned()
        .for_each(|a| {
            assert_eq!(weird_addition(weird_addition(a, a), a), weird_addition(a, a));
        })
}