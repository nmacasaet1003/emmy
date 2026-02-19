use std::process::Command;
use std::fs;
use std::io::Write;
use tokio::select;
use quote::quote;
use syn::{Expr, ExprCall, ExprPath, PathArguments, GenericArgument, ExprBlock, Stmt};

const ALGEBRAIC_PROPERTIES: [&'static str; 5] = ["associativity", "commutativity", "idempotence", "monotonically_increasing", "monotonically_decreasing"];
const UNARY_PROPERTIES: [&'static str; 2] = ["unary_commutativity", "unary_idempotence"];

/**
%%%%%%%%%%%%%%%%%%%%%%%%%%%% EMMY: ALGEBRAIC PROPERTY VERIFIER %%%%%%%%%%%%%%%%%%%%%%%%%%%%

Conor Power, Shadaj Laddad, Nathaniel Macasaet, Chae Yeon Lee

Welcome to Emmy! This verifier is able to test any user defined function (UDF) for the five
main algebraic properties that we study:
- associativity
- commutativity
- idempotence
- monotonically increasing
- monotonically decreasing

For any UDF, this program generates a test harness for each of the five properties, and runs
each harness against both Libfuzzer and Kani, for a total of ten tests. The program then
outputs the results to the user, showing which properties were verified.

The purpose of this program is to allow the user to verify which properties their UDF may
have, allowing them to use their UDFs in optimization paradigms that may be non-obvious.
**/


/* Takes the result of syn::parse_quote!() and extracts the types and the closure itself into strings */
fn extract_parts(expr: &Expr) -> Option<(Vec<String>, String)> {
    if let Expr::Call(ExprCall { func, args, .. }) = expr {
        if let Expr::Path(ExprPath { path, .. }) = &**func {
            if let Some(last_segment) = path.segments.last() {
                if let PathArguments::AngleBracketed(generics) = &last_segment.arguments {
                    
                    let type_params: Vec<String> = generics.args.iter()
                        .map(|arg| quote!(#arg).to_string())
                        .collect();
                    
                    if let Some(Expr::Block(expr_block)) = args.first() {
                        if let Some(Stmt::Expr(closure_expr, _)) = expr_block.block.stmts.first() {
                            let closure_str = quote!(#closure_expr).to_string();
                            return Some((type_params, closure_str));
                        }
                    }
                }
            }
        }
    }
    None
}


/* Generates the test harnesses used by Libfuzzer and Kani */
fn generate_test_harness_binary(property: &str, function_name: &str) -> anyhow::Result<()> {
    
    /* Generate the file that will contain the harness found in /tests */
    let path = "tests/".to_string() + property + "_test.rs";
    let mut harness_file = fs::File::create(path)?;

    /* Identify the proper prefix/intermediate/postfix files */
    let prefix = fs::read_to_string("src/prefix_files/".to_string() + property + "_prefix.rs")?;
    let postfix = fs::read_to_string("src/postfix_files/".to_string() + property + "_postfix.rs")?;
    let intermediate = fs::read_to_string("src/intermediate_files/".to_string() + property + "_intermediate.rs")?;

    /* Obtain the proper assertion statement for the desired property */
    let harness_body_string = match property {
        "associativity" => function_name.to_string() + "(" + function_name + "(a, b), c), "
            + function_name + "(a, " + function_name + "(b, c))",
        "commutativity" => function_name.to_string() + "(a, b), " + function_name + "(b, a)",
        "idempotence" => function_name.to_string() + "(" + function_name + "(a, a), a), " 
            + function_name + "(a, a)",
        "monotonically_increasing" => function_name.to_string() + "(a, b) >= a",
        "monotonically_decreasing" => function_name.to_string() + "(a, b) <= a",
        "injectivity" => function_name.to_string() + "(a), " + function_name + "(b)",
        _ => "Property not found.".to_string(),
    };

    /* Write all the content to the harness file */
    harness_file.write_all(prefix.as_bytes())?;
    harness_file.write_all(harness_body_string.as_bytes())?;
    harness_file.write_all(intermediate.as_bytes())?;
    harness_file.write_all(harness_body_string.as_bytes())?;
    harness_file.write_all(postfix.as_bytes())?;

    Ok(())

}

/* Generates the test harnesses used by Libfuzzer and Kani */
fn generate_test_harness_unary(property: &str, expr: &syn::Expr) -> anyhow::Result<()> {
    
    /* Generate the file that will contain the harness found in /tests */
    let path = "tests/".to_string() + property + "_test.rs";
    let mut harness_file = fs::File::create(path)?;

    /* Identify the proper prefix/intermediate/postfix files */
    let prefix = fs::read_to_string("src/prefix_files/".to_string() + property + "_prefix.rs")?;
    let postfix = fs::read_to_string("src/postfix_files/".to_string() + property + "_postfix.rs")?;
    let intermediate = fs::read_to_string("src/intermediate_files/".to_string() + property + "_intermediate.rs")?;

    /* Extract the types and closure from the expression */
    if let Some((types, closure)) = extract_parts(&expr) {

            
            /* Create two strings needed in the unary test: */
            /* Type annotation for the closure: i.e. "(usize, ()) -> ()" */
            /* The types themselves needed for the harness .with_typed() function: i.e. "usize, (), ()" */
            
            let closure_type_annotation = types[0].to_string() + ", " + &types[1] + ") -> " + &types[2] + " = "; 
            let types_as_list = types[0].to_string() + ", " + &types[1] + ", " + &types[1];

            /* Write all the content to the harness file */
            harness_file.write_all(prefix.as_bytes())?;
            harness_file.write_all(types_as_list.as_bytes())?;
            harness_file.write_all(intermediate.as_bytes())?;
            harness_file.write_all(closure_type_annotation.as_bytes())?;
            harness_file.write_all(closure.as_bytes())?;
            harness_file.write_all(postfix.as_bytes())?;
        }

    Ok(())

}

/* Submits the needed commands to run the tests */
async fn verify(property: &str, expr: &syn::Expr, function_name: &str, unary: bool) {

    /* Generate the test harness files for each property */
    if unary {
        let _ = generate_test_harness_unary(property, &expr);
    } else {
        let _ = generate_test_harness_binary(property, function_name);
    }

    /* Run each test in parallel, aborting the other once one finishes */ 
    let _ = select! {

        _ = libfuzzer_verify(property) => {}
        _ = kani_verify(property) => {}

    };
    
}

async fn libfuzzer_verify(property: &str) {

    /* Create the test harness name that each engine will look for */
    let libfuzzer_harness = property.to_string() + "_test";

    /* Run the Libfuzzer test using Bolero */
    let output_fuzz = Command::new("cargo")
        .arg("bolero")
        .arg("test")
        .arg(&libfuzzer_harness)
        .arg("--engine")
        .arg("libfuzzer")
        .arg("--engine-args=-max_total_time=1")
        .output()
        .expect("Failed to execute fuzzer");

    /* If fuzzing does not succeed, write the output to a file, otherwise tell the user it passed */
    if !output_fuzz.status.success() {
        eprintln!("Fuzz target failed: {}", property);

        let mut file = fs::File::create(format!("failure_output_files/{}_fuzz_failure_output.txt", property))
            .expect("Failed to create output file");

        file.write_all(&output_fuzz.stdout).expect("Failed to write stdout to file");
        file.write_all(&output_fuzz.stderr).expect("Failed to write stderr to file");
    } else {
        println!("Fuzz target passed: {}", property);

        let mut file = fs::File::create(format!("success_output_files/{}_fuzz_success_output.txt", property))
            .expect("Failed to create output file");

        file.write_all(&output_fuzz.stdout).expect("Failed to write stdout to file");
        file.write_all(&output_fuzz.stderr).expect("Failed to write stderr to file");
    }

}

async fn kani_verify(property: &str) {

    /* Create the test harness name that each engine will look for */
    let kani_harness = property.to_string() + "_test";

    /* Run the Kani test using Bolero */ 
    let output_kani = Command::new("cargo")
        .arg("bolero")
        .arg("test")
        .arg(&kani_harness)
        .arg("--engine")
        .arg("kani")
        .arg("--engine-args=-max_total_time=1")
        .output()
        .expect("Failed to execute Kani");
    
    /* Convert stdout and stderr to strings for searching */
    let stdout_str = String::from_utf8_lossy(&output_kani.stdout);
    let stderr_str = String::from_utf8_lossy(&output_kani.stderr);
    
    /* Check if "assertion failed" appears in the Failed checks section */
    let has_assertion_failure = stdout_str.contains("Failed Checks: assertion failed") 
        || stderr_str.contains("Failed Checks: assertion failed");

    /* If fuzzing does not succeed, write the output to a file, otherwise tell the user it passed */
    if !output_kani.status.success() && has_assertion_failure {
        eprintln!("Kani target failed: {}", property);

        let mut file = fs::File::create(format!("failure_output_files/{}_kani_failure_output.txt", property))
            .expect("Failed to create output file");

        file.write_all(&output_kani.stdout).expect("Failed to write stdout to file");
        file.write_all(&output_kani.stderr).expect("Failed to write stderr to file");
    } else {
        println!("Kani target passed: {}", property);

        let mut file = fs::File::create(format!("success_output_files/{}_kani_success_output.txt", property))
            .expect("Failed to create output file");

        file.write_all(&output_kani.stdout).expect("Failed to write stdout to file");
        file.write_all(&output_kani.stderr).expect("Failed to write stderr to file");
    }

}

#[tokio::main]
async fn main() {

    /* Write the name of the desired function and the desired expression */
    /* As of right now, this is a temporary structure to work with both functions and closures */
    let function_name = "weird_addition";
    let expr: syn::Expr = syn::parse_quote!(stageleft :: runtime_support :: fn2_borrow_mut_type_hint :: < usize , usize , () > ({ | count , x | * count += x }));

    /* Alert the user that we are starting! */
    println!("Starting algebraic properties tests...");
    println!("----------------------------------------");

    /* Iterate through the algebraic properties and test the function against each one */
    for property in UNARY_PROPERTIES.iter() {
        println!("Testing property: {}", property);
        verify(property, &expr, function_name, true).await;
        println!("----------------------------------------");
    }

}



