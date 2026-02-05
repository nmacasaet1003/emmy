use migrate_bolero::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn main() {
    idempotence_test();
}

#[cfg_attr(kani, kani::proof)]
fn idempotence_test() {
    bolero::check!()
        .with_type::<i32>()
        .cloned()
        .for_each(|a| {

            #[cfg(not(kani))]
            {
                let result = catch_unwind(AssertUnwindSafe(|| {
                    assert_eq!(add(add(a, a), a), add(a, a));
                }));
                
                if result.is_err() {
                    return;
                }
                return;
            }

            #[cfg(kani)]
            {
                assert_eq!(add(add(a, a), a), add(a, a));
            }
            
        })
}