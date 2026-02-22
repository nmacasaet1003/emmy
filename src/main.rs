use std::process::Command;
use std::fs;
use std::io::Write;
use migrate_bolero::{commutativity_file_contents, idempotence_file_contents, injectivity_file_contents};
use tokio::select;
use quote::{quote, ToTokens};
use syn::{Expr, ExprCall, ExprPath, PathArguments, GenericArgument, ExprBlock, Stmt};

const UNARY_PROPERTIES: [&'static str; 3] = ["unary_commutativity", "unary_idempotence", "unary_injectivity"];

/**
%%%%%%%%%%%%%%%%%%%%%%%%%%%% EMMY: ALGEBRAIC PROPERTY VERIFIER %%%%%%%%%%%%%%%%%%%%%%%%%%%%

Conor Power, Shadaj Laddad, Nathaniel Macasaet, Chae Yeon Lee

Welcome to Emmy! This verifier is able to test any closure for the three
main algebraic properties that we study:
- commutativity
- idempotence
- injectivity

For any closure, this program generates a test harness for each of the three properties, and runs
each harness against both Libfuzzer and Kani, for a total of six tests. The program then
outputs the results to the user, showing which properties were verified.

The purpose of this program is to allow the user to verify which properties their closure may
have, allowing them to use their closures in optimization paradigms that may be non-obvious.
**/

/* Generates the test harnesses used by Libfuzzer and Kani */
fn generate_test_harness(property: &str, expr: &syn::Expr) -> anyhow::Result<()> {
    
    /* Generate the file that will contain the harness found in /tests */
    let path = "tests/".to_string() + property + "_test.rs";
    let mut harness_file = fs::File::create(path)?;

    let contents = match property {
        "unary_commutativity" => commutativity_file_contents(expr),
        "unary_idempotence" => idempotence_file_contents(expr.clone()),
        "unary_injectivity" => injectivity_file_contents(expr.clone()),
        _ => syn::parse_quote!(()),
    };
    
    harness_file.write_all(contents.to_token_stream().to_string().as_bytes())?;
    Ok(())

}

/* Submits the needed commands to run the tests */
async fn verify(property: &str, expr: &syn::Expr) {

    /* Generate the test harness files for each property */
    let _ = generate_test_harness(property, &expr);

    /* Run each test in parallel, aborting the other once one finishes */ 
    let _ = select! {

        _ = libfuzzer_verify(property) => {}
        _ = kani_verify(property) => {}

    };
    
}

async fn libfuzzer_verify(property: &str) {

    /* Create the test harness name that each engine will look for */
    let libfuzzer_harness = property.to_string() + "_tester";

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

    /* Denote the closure we are working with, in Hydro structure */
    let expr: syn::Expr = syn::parse_quote!(stageleft :: runtime_support :: fn2_borrow_mut_type_hint :: < usize , usize , () > ({ | count , x | * count += 1 }));

    /* Alert the user that we are starting! */
    println!("Starting algebraic properties tests...");
    println!("----------------------------------------");

    /* Iterate through the algebraic properties and test the function against each one */
    for property in UNARY_PROPERTIES.iter() {
        println!("Testing property: {}", property);
        verify(property, &expr).await;
        println!("----------------------------------------");
    }

}



