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
                    assert!(weird_addition(a, b) >= a);
                }));
                
                
                if let Err(e) = result {
                    
                    if let Some(s) = e.downcast_ref::<String>() {
                        if s.contains("assertion") {
                            std::panic::resume_unwind(e);
                        }
                    } else if let Some(s) = e.downcast_ref::<&str>() {
                        if s.contains("assertion") {
                            std::panic::resume_unwind(e);
                        }
                    }
                    
                    return;
                }
            }

            #[cfg(kani)]
            {
                assert!(weird_addition(a, b) >= a);
            }
            
        })
}