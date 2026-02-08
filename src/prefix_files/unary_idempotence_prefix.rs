use std::panic::{catch_unwind, AssertUnwindSafe};

fn main() {
    unary_idempotence_test();
}

#[cfg_attr(kani, kani::proof)]
fn unary_idempotence_test() {
    bolero::check!()
        .with_type::<(