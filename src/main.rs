use std::process::Command;
use std::fs;
use std::io::Write;
use tokio::select;

const ALGEBRAIC_PROPERTIES: [&'static str; 5] = ["associativity", "commutativity", "idempotence", "monotonically_increasing", "monotonically_decreasing"];

/**
%%%%%%%%%%%%%%%%%%%%%%%%%%%% EMMY: ALGEBRAIC PROPERTY VERIFIER %%%%%%%%%%%%%%%%%%%%%%%%%%%%

Conor Power, Nathaniel Macasaet, Chae Yeon Lee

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

Programmer notes:
- The test harness generation, testing, and overall basic functionality does work.
- The UDF must be defined in lib.rs.
- The program has some limitations/edge cases:
    - This program can only test one function at a time.
    - This program can only handle a fixed datatype.
    - The program does not compile if the test files contain a function that is no longer
    defined in lib.rs.
    - The user must specify in main.rs which function in lib.rs they would like to verify
    - The output from the engines themselves (Libfuzzer/Kani) is not shown, just pass or
    failure. Therefore, the user does not know whether a test failed due to some error with the
    test files, overflow, or any other error out of the user's control. The output is shown
    in output files, if a failure does occur.
    - Error handling in file generation and whatnot is not really accounted for just yet.
**/

/* Generates the test harnesses used by Libfuzzer and Kani */ 
fn generate_test_harness(property: &str, function_name: &str) -> anyhow::Result<()> {
    
    /* Generate the file that will contain the harness found in /tests */
    let path = "tests/".to_string() + property + "_test.rs";
    let mut harness_file = fs::File::create(path)?;

    /* Identify the proper prefix/postfix files */
    let prefix = fs::read_to_string("src/prefix_files/".to_string() + property + "_prefix.rs")?;
    let postfix = fs::read_to_string("src/postfix_files/".to_string() + property + "_postfix.rs")?;

    /* Obtain the proper assertion statement for the desired property */
    let harness_body_string = 
        match property {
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

    /* Write the three results in the harness file, in the order prefix -> assertion -> postfix */
    harness_file.write_all(prefix.as_bytes())?;
    harness_file.write_all(harness_body_string.as_bytes())?;
    harness_file.write_all(postfix.as_bytes())?;

    Ok(())

}

/* Submits the needed commands to run the tests */
async fn verify(property: &str, function_name: &str) {

    /* Generate the test harness files for each property */
    let _ = generate_test_harness(property, function_name);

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

    /* If Kani does not succeed, write the output to a file, otherwise tell the user it passed */
    if !output_kani.status.success() {
        eprintln!("Kani target failed: {}", property);

        let mut file = fs::File::create(format!("failure_output_files/{}_kani_failure_output.txt", property))
            .expect("Failed to create output file");

        file.write_all(&output_kani.stdout).expect("Failed to write stdout to file");
        file.write_all(&output_kani.stderr).expect("Failed to write stderr to file");
    } else {
        println!("Kani target passed: {}", property);
    }

}

#[tokio::main]
async fn main() {

    /* USER: Write the name of the desired function here. It MUST be defined in lib.rs */
    let function_name = "max";

    /* Alert the user that we are starting! */
    println!("Starting algebraic properties tests...");
    println!("Testing for function: {}", function_name);
    println!("----------------------------------------");

    /* Iterate through the five algebraic properties and test the function against each one */
    for property in ALGEBRAIC_PROPERTIES.iter() {
        println!("Testing property: {}", property);
        verify(property, function_name).await;
        println!("----------------------------------------");
    }
    
}

