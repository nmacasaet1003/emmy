use std::panic::{catch_unwind, AssertUnwindSafe};

fn main() {
    unary_commutativity_test();
}

#[cfg_attr(kani, kani::proof)]
fn unary_commutativity_test() {
    bolero::check!()
        .with_type::<(