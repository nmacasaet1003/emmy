use std::panic::{catch_unwind, AssertUnwindSafe};
use bolero::{TypeGenerator, Test};
use std::fmt::Debug;
use std::panic::RefUnwindSafe;

fn main() {
    unary_injectivity_test();
}

fn injectivity_tester<A: Clone + TypeGenerator + Debug + RefUnwindSafe + PartialEq, 
                        T: TypeGenerator + Debug + Clone + RefUnwindSafe + PartialEq, 
                        F: RefUnwindSafe + Fn(&mut A, T) -> ()>(op: F) {
    bolero::check!()
        .with_type::<(A, T, T)>()
        .cloned()
        .for_each(|(mut v1, u1, u2): (A, T, T)| {
            
            let mut v2 = v1.clone();

            #[cfg(not(kani))]
            {
                
                let result = catch_unwind(AssertUnwindSafe(|| {

                    op(&mut v1, u1.clone());
                    op(&mut v2, u2.clone());
                    
                    if v1 != v2 {
                        assert_ne!(u1, u2);
                    }
                    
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
                
                op(&mut v1, u1.clone());
                op(&mut v2, u2.clone());
                
                if v1 != v2 {
                    assert_ne!(u1, u2);
                }
            }
           
        })
}

#[cfg_attr(kani, kani::proof)]
fn unary_injectivity_test() {
    let op = stageleft :: runtime_support :: fn2_borrow_mut_type_hint :: < usize , usize , () > ({ | count , x | * count += x });
    injectivity_tester(op);
}