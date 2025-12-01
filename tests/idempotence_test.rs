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
            assert_eq!(max(max(a, a), a), max(a, a));
        })
}