fn main() {
    unary_idempotence_test();
}

#[cfg_attr(kani, kani::proof)]
fn unary_idempotence_test() {
    bolero::check!()
        .with_type::<(usize, ())>()
        .cloned()
        .for_each(|(mut v1, u1)| {

            let op = |count: &mut usize, _| *count = (*count).wrapping_add(1);

            let mut v2 = v1.clone();
            
            op(&mut v1, u1);
            op(&mut v2, u1);
            op(&mut v2, u1);
            
            assert!(v1 == v2);
           
        })
}