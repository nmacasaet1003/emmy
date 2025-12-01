use std::process::Command;
use std::fs;
use std::io::Write;

const ALGEBRAIC_PROPERTIES: [&'static str; 5] = ["associativity", "commutativity", "idempotence", "monotonically_increasing", "monotonically_decreasing"];

fn generate_test_harness(property: &str, function_name: &str) -> anyhow::Result<()> {
    
    let path = "tests/".to_string() + property + "_test.rs";
    let mut harness_file = fs::File::create(path)?;
    let prefix = fs::read_to_string("src/prefix_files/".to_string() + property + "_prefix.rs")?;
    let postfix = fs::read_to_string("src/postfix_files/".to_string() + property + "_postfix.rs")?;
    let harness_body_string = 
        match property {
            "associativity" => function_name.to_string() + "(" + function_name + "(a, b), c), "
                + function_name + "(a, " + function_name + "(b, c))",
            "commutativity" => function_name.to_string() + "(a, b), " + function_name + "(b, a)",
            "idempotence" => function_name.to_string() + "(" + function_name + "(a, a), a), " 
                + function_name + "(a, a)",
            "monotonically_increasing" => function_name.to_string() + "(a, b) >= a",
            "monotonically_decreasing" => function_name.to_string() + "(a, b) <= a",
            _ => "Property not found.".to_string(),
        };

    harness_file.write_all(prefix.as_bytes())?;
    harness_file.write_all(harness_body_string.as_bytes())?;
    harness_file.write_all(postfix.as_bytes())?;

    Ok(())

}

fn test_property(property: &str, function_name: &str) {

    let _ = generate_test_harness(property, function_name);
    let libfuzzer_harness = property.to_string() + "_test";
    let kani_harness = property.to_string() + "_test";

    let output_fuzz = Command::new("cargo")
        .arg("bolero")
        .arg("test")
        .arg(&libfuzzer_harness)
        .arg("--engine")
        .arg("libfuzzer")
        .arg("--engine-args=-max_total_time=1")
        .output()
        .expect("Failed to execute fuzzer");

    if !output_fuzz.status.success() {
        eprintln!("Fuzz target failed: {}", property);

        let mut file = fs::File::create(format!("{}_fuzz_failure_output.txt", property))
            .expect("Failed to create output file");

        file.write_all(&output_fuzz.stdout).expect("Failed to write stdout to file");
        file.write_all(&output_fuzz.stderr).expect("Failed to write stderr to file");
    } else {
        println!("Fuzz target passed: {}", property);
    }

    let output_kani = Command::new("cargo")
        .arg("bolero")
        .arg("test")
        .arg(&kani_harness)
        .arg("--engine")
        .arg("kani")
        .arg("--engine-args=-max_total_time=1")
        .output()
        .expect("Failed to execute Kani");

    if !output_kani.status.success() {
        eprintln!("Kani target failed: {}", property);

        let mut file = fs::File::create(format!("{}_kani_failure_output.txt", property))
            .expect("Failed to create output file");

        file.write_all(&output_kani.stdout).expect("Failed to write stdout to file");
        file.write_all(&output_kani.stderr).expect("Failed to write stderr to file");
    } else {
        println!("Kani target passed: {}", property);
    }
    
}

fn main() {

    let function_name = "max";
    println!("Starting algebraic properties tests...");
    println!("Testing for function: {}", function_name);
    println!("----------------------------------------");

    for property in ALGEBRAIC_PROPERTIES.iter() {
        println!("Testing property: {}", property);
        test_property(property, function_name);
        println!("----------------------------------------");
    }
    
}

