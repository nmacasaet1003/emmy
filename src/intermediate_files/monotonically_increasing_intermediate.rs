);
                }));
                
                if result.is_err() {
                    return;
                }
                return;
            }

            #[cfg(kani)]
            {
                assert!(