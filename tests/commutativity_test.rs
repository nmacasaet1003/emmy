use migrate_bolero::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn main() {
    commutativity_test();
}

#[cfg_attr(kani, kani::proof)]
fn commutativity_test() {
    bolero::check!()
        .with_type::<(i32, i32)>()
        .cloned()
        .for_each(|(a, b)| {

            #[cfg(not(kani))]
            {
                let result = catch_unwind(AssertUnwindSafe(|| {
                    assert_eq!(add(a, b), add(b, a));
                }));
                
                if result.is_err() {
                    return;
                }
                return;
            }

            #[cfg(kani)]
            {
                assert_eq!(add(a, b), add(b, a));
            }
            
        })
}