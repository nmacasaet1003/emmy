use migrate_bolero::*;

fn main() {
    injectivity_test();
}

#[cfg_attr(kani, kani::proof)]
fn injectivity_test() {
    bolero::check!()
        .with_type::<(i32, i32)>()
        .cloned()
        .for_each(|(a, b)| {
            if a != b {
                assert_ne!(f(a), f(b));
            }
        })
}