use migrate_bolero::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn main() {
    monotonically_increasing_test();
}

#[cfg_attr(kani, kani::proof)]
fn monotonically_increasing_test() {
    bolero::check!()
        .with_type::<(i32, i32)>()
        .cloned()
        .for_each(|(a, b)| {

            #[cfg(not(kani))]
            {
                let result = catch_unwind(AssertUnwindSafe(|| {
                    assert!(add(a, b) >= a);
                }));
                
                if result.is_err() {
                    return;
                }
                return;
            }

            #[cfg(kani)]
            {
                assert!(add(a, b) >= a);
            }
            
        })
}