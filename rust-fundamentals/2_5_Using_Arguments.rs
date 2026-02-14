use std::io::{self, Write};

fn sum(numbers: &[i32]) -> i32 {
    let mut result = 0;
    for number in numbers {
        result += number;
    }
    result
}

fn avg(numbers: &[i32]) -> f32 {
    let result = (sum(&numbers) as f32) / (numbers.len() as f32);    
    result
}

fn main() {
    // Prompt user for array length
    println!("Enter array length: ");
    io::stdout().flush().unwrap(); // Make sure prompt appears before input "inline"
    
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    
    // Parse the input to u8
    let array_length: usize = input.trim().parse().expect("Please enter a valid number");
    
    // Create a vector with that length
    let mut my_array = vec![0; array_length];
    
    println!("Created array with length: {}", array_length);
    
    // Example: fill the array with user input
    for i in 0..array_length {
        print!("Enter element {}: ", i);
        // Flush stdout to ensure the prompt appears immediately (print! lacks a newline)
        io::stdout().flush().unwrap();
        
        let mut input = String::new();
        // Read the entire line from the keyboard into the buffer
        io::stdin().read_line(&mut input).unwrap();
      
        // trim(): Removes the invisible \n (newline) at the end of the input
        // parse(): Converts the string into the number type used by the array
        // expect(): Crashes the program with a custom message if input isn't a number
        my_array[i] = input.trim().parse().expect("Please enter a valid number");
    }
    
    println!("Your array: {:?}", my_array);

    let result_sum = sum(&my_array);
    println!("The sum is {}", result_sum);
    let result_avg = avg(&my_array);
    println!("The average is {}", result_avg);
}
