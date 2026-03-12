use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::process;

fn main() -> io::Result<()> {
    // Collect command line arguments
    let args: Vec<String> = env::args().collect();

    // Ensure the correct number of arguments is provided
    if args.len() != 3 {
        eprintln!("Usage: {} <file1> <file2>", args[0]);
        process::exit(1);
    }

    let file1_path = &args[1];
    let file2_path = &args[2];

    // Open both files
    let file1 = File::open(file1_path).unwrap_or_else(|err| {
        eprintln!("Error opening {}: {}", file1_path, err);
        process::exit(1);
    });
    
    let file2 = File::open(file2_path).unwrap_or_else(|err| {
        eprintln!("Error opening {}: {}", file2_path, err);
        process::exit(1);
    });

    // Create buffered readers for efficient line-by-line reading
    let mut reader1 = BufReader::new(file1).lines();
    let mut reader2 = BufReader::new(file2).lines();

    let mut line_num = 1;
    let mut differences_found = false;

    // Loop through both files line by line
    loop {
        let line1_opt = reader1.next();
        let line2_opt = reader2.next();

        match (line1_opt, line2_opt) {
            // Both files have a line to read
            (Some(Ok(l1)), Some(Ok(l2))) => {
                if l1 != l2 {
                    println!("Difference at line {}:", line_num);
                    println!("< {}", l1);
                    println!("> {}", l2);
                    println!("---");
                    differences_found = true;
                }
            }
            // File 1 has extra lines
            (Some(Ok(l1)), None) => {
                println!("Difference: {} has extra lines starting at line {}", file1_path, line_num);
                println!("< {}", l1);
                differences_found = true;
                break;
            }
            // File 2 has extra lines
            (None, Some(Ok(l2))) => {
                println!("Difference: {} has extra lines starting at line {}", file2_path, line_num);
                println!("> {}", l2);
                differences_found = true;
                break;
            }
            // Both files reached EOF naturally
            (None, None) => break,
            
            // Handle file reading errors
            _ => {
                eprintln!("Error reading lines from files.");
                process::exit(1);
            }
        }
        line_num += 1;
    }

    // Output if files are identical
    if !differences_found {
        println!("Comparing files {} and {}... No differences encountered.", file1_path, file2_path);
    }

    Ok(())
}