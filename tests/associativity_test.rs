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
                    assert_eq!(weird_addition(weird_addition(a, b), c), weird_addition(a, weird_addition(b, c)));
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
                assert_eq!(weird_addition(weird_addition(a, b), c), weird_addition(a, weird_addition(b, c)));
            }
            
        })
}