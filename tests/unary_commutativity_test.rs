use std::panic::{catch_unwind, AssertUnwindSafe};

fn main() {
    unary_commutativity_test();
}

#[cfg_attr(kani, kani::proof)]
fn unary_commutativity_test() {
    bolero::check!()
        .with_type::<(usize, usize, usize)>()
        .cloned()
        .for_each(|(mut v1, u1, u2)| {

            let op: fn(&mut usize, usize) -> () = | count , x | * count += x;
            let mut v2 = v1.clone();

            #[cfg(not(kani))]
            {
                
                let result = catch_unwind(AssertUnwindSafe(|| {
                    
                    op(&mut v1, u1);
                    op(&mut v1, u2);
                    op(&mut v2, u2);
                    op(&mut v2, u1);
                    
                    assert_eq!(v1, v2);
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
                
                op(&mut v1, u1);
                op(&mut v1, u2);
                op(&mut v2, u2);
                op(&mut v2, u1);
                
                assert_eq!(v1, v2);
            }
           
        })
}