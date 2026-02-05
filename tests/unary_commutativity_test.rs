use std::panic::{catch_unwind, AssertUnwindSafe};

fn main() {
    unary_commutativity_test();
}

#[cfg_attr(kani, kani::proof, kani::should_panic)]
fn unary_commutativity_test() {
    bolero::check!()
        .with_type::<(usize, (), ())>()
        .cloned()
        .for_each(|(mut v1, u1, u2)| {

            #[cfg(not(kani))]
            {
                
                let result = catch_unwind(AssertUnwindSafe(|| {
                    let op = |count: &mut usize, _| *count += 1;
                    let mut v2 = v1.clone();
                    
                    op(&mut v1, u1);
                    op(&mut v1, u2);
                    op(&mut v2, u2);
                    op(&mut v2, u1);
                    
                    assert_eq!(v1, v2);
                }));
                
                if result.is_err() {
                    return;
                }
                return;
            }
            
            #[cfg(kani)]
            {
                
                let op = |count: &mut usize, _| *count += 1;
                let mut v2 = v1.clone();
                
                op(&mut v1, u1);
                op(&mut v1, u2);
                op(&mut v2, u2);
                op(&mut v2, u1);
                
                assert_eq!(v1, v2);
            }
           
        })
}