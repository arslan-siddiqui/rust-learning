use std::env;
use std::io;
use std::path::Path;
use std::fs::File;
use std::io::{BufRead, BufReader};


fn main() {

    // Enter the name of file to read
    println!("Please enter the file name to be read?");
    let mut file_name = String::new();
    io::stdin().read_line(&mut file_name).expect("Failed to read input");

    // The first argument is the path that was used to call the program.
    let path_args: Vec<String> = env::args().collect();

    let file_path = Path::new(&path_args[0]).join(&file_name.trim());
    
    println!("My file path is {}.", file_path.display());

    let file = File::open(&file_name.trim());
    let file = match file {
        Ok(file) => file,
        Err(error) => {
            match error.kind() {
                std::io::ErrorKind::NotFound => {
                    panic!("File not found: {}", error)
                }
                _ => {
                    panic!("Error opening file: {}", error)
                }
            }
        }
    };
    
    let reader = BufReader::new(file);
    for line in reader.lines() {
        match line {
            Ok(line) => println!("{}", line),
            Err(error) => {
                panic!("Error reading line: {}", error)
            }
        }
    }
}
