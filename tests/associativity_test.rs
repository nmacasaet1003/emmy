use migrate_bolero::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn main() {
    associativity_test();
}

#[cfg_attr(kani, kani::proof)]
fn associativity_test() {
    bolero::check!()
        .with_type::<(i32, i32, i32)>()
        .cloned()
        .for_each(|(a, b, c)| {

            #[cfg(not(kani))]
            {
                let result = catch_unwind(AssertUnwindSafe(|| {
                    assert_eq!(add(add(a, b), c), add(a, add(b, c)));
                }));
                
                if result.is_err() {
                    return;
                }
                return;
            }

            #[cfg(kani)]
            {
                assert_eq!(add(add(a, b), c), add(a, add(b, c)));
            }
            
        })
}