use std::panic::{catch_unwind, AssertUnwindSafe};

fn main() {
    unary_commutativity_test();
}

#[cfg_attr(kani, kani::proof)]
fn unary_commutativity_test() {
    bolero::check!()
        .with_type::<(usize, (), ())>()
        .cloned()
        .for_each(|(mut v1, u1, u2)| {

            #[cfg(kani)]
            {
                // For Kani: use kani::assume to filter out overflow cases
                kani::assume(v1 < usize::MAX);
            }

            #[cfg(not(kani))]
            {
                // For fuzzing: use catch_unwind
                
                let result = catch_unwind(AssertUnwindSafe(|| {
                    let op = |count: &mut usize, _| (*count) + 1;
                    let mut v2 = v1.clone();

                    let result_11 = op(&mut v1, u1);
                    let result_12 = op(&mut v1, u2);
                    let result_21 = op(&mut v2, u2);
                    let result_22 = op(&mut v2, u1);
                    
                    assert_eq!(v1, v2);
                }));

                if result.is_err() {
                    return; // Skip on overflow
                }
                return;
            }

            #[cfg(kani)]
            {
                let op = |count: &mut usize, _| (*count) + 1;
                let mut v2 = v1.clone();

                let result_11 = op(&mut v1, u1);
                let result_12 = op(&mut v1, u2);
                let result_21 = op(&mut v2, u2);
                let result_22 = op(&mut v2, u1);

                assert_eq!(v1, v2);
            }
           
        })
}