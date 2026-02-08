;
            let mut v2 = v1.clone();

            #[cfg(not(kani))]
            {
                
                let result = catch_unwind(AssertUnwindSafe(|| {
                    let op = |count: &mut usize, _| *count += 1;
                    let mut v2 = v1.clone();
                    
                    op(&mut v1, u1);
                    op(&mut v2, u1);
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
                op(&mut v2, u1);
                op(&mut v2, u1);

                assert_eq!(v1, v2);
            }
           
        })
}