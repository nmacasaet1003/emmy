pub fn weird_addition(a: i32, b: i32) -> i32 {
    a + b + 42
}

pub fn f(x: i32) -> i32 {
    x
}

pub fn commutativity_file_contents(expr: &syn::Expr) -> syn::File {
    syn::parse_quote!(
        use std::panic::{catch_unwind, AssertUnwindSafe};
        use bolero::{TypeGenerator, Test};
        use std::fmt::Debug;
        use std::panic::RefUnwindSafe;

        fn main() {
            unary_commutativity_test();
        }

        fn unary_commutativity_tester<A: Clone + TypeGenerator + Debug + RefUnwindSafe + PartialEq, 
                                T: TypeGenerator + Debug + Clone + RefUnwindSafe, 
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
                            op(&mut v1, u2.clone());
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
                        
                        op(&mut v1, u1.clone());
                        op(&mut v1, u2.clone());
                        op(&mut v2, u2);
                        op(&mut v2, u1);
                        
                        assert_eq!(v1, v2);
                    }
                
                })
        }

        #[cfg_attr(kani, kani::proof)]
        fn unary_commutativity_test() {
            let op = #expr;
            unary_commutativity_tester(op);
        }
    )
}

pub fn idempotence_file_contents(expr: syn::Expr) -> syn::File {
    syn::parse_quote!(
        use std::panic::{catch_unwind, AssertUnwindSafe};
        use bolero::{TypeGenerator, Test};
        use std::fmt::Debug;
        use std::panic::RefUnwindSafe;

        fn unary_idempotence_tester<A: Clone + TypeGenerator + Debug + RefUnwindSafe + PartialEq, 
                            T: TypeGenerator + Debug + Clone + RefUnwindSafe, 
                            F: RefUnwindSafe + Fn(&mut A, T) -> ()>(op: F) {
            bolero::check!()
                .with_type::<(A, T)>()
                .cloned()
                .for_each(|(mut v1, u1): (A, T)| {

                    let mut v2 = v1.clone();

                    #[cfg(not(kani))]
                    {
                        
                        let result = catch_unwind(AssertUnwindSafe(|| {
                            
                            op(&mut v1, u1.clone());
                            op(&mut v2, u1.clone());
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
                        
                        op(&mut v1, u1.clone());
                        op(&mut v2, u1.clone());
                        op(&mut v2, u1);

                        assert_eq!(v1, v2);
                    }
                
                })
        }

        fn main() {
            unary_idempotence_test();
        }

        #[cfg_attr(kani, kani::proof)]
        fn unary_idempotence_test() {
            let op = #expr;
            unary_idempotence_tester(op);
        }
    )
}

pub fn injectivity_file_contents(expr: syn::Expr) -> syn::File {
    syn::parse_quote!(
        use std::panic::{catch_unwind, AssertUnwindSafe};
        use bolero::{TypeGenerator, Test};
        use std::fmt::Debug;
        use std::panic::RefUnwindSafe;

        fn main() {
            unary_injectivity_test();
        }

        fn unary_injectivity_tester<A: Clone + TypeGenerator + Debug + RefUnwindSafe + PartialEq, 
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
                            
                            if v1 == v2 {
                                assert_eq!(u1, u2);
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
                        
                        if v1 == v2 {
                            assert_eq!(u1, u2);
                        }
                    }
                
                })
        }

        #[cfg_attr(kani, kani::proof)]
        fn unary_injectivity_test() {
            let op = #expr;
            unary_injectivity_tester(op);
        }
    )
}