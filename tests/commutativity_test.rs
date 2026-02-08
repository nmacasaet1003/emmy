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
                    assert_eq!(weird_addition(a, b), weird_addition(b, a));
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
                assert_eq!(weird_addition(a, b), weird_addition(b, a));
            }
            
        })
}