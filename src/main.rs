use std::io;

fn main() {
    let mut vectored_stack: Vec<i32> = Vec::new();
    
    println!("Choose Operation:");
    println!("1. Peek");
    println!("2. Push");
    println!("3. Pop");
    println!("4. Exit");
    
    
    loop {
        let mut user_selection = String::new();

        io::stdin()
                .read_line(&mut user_selection)
                .expect("Error reading from input");

        let user_selection: u8 = user_selection
                .trim()
                .parse()
                .expect("Failed to parse the selection");
    
        match user_selection {
            1 => peek_inside(&vectored_stack),
            2 => push_to_stack(&mut vectored_stack),
            3 => pop_from_stack(&mut vectored_stack),
            4 => break,
            _ => println!("Wrong Choice")
        };
    }

}

fn push_to_stack(vec: &mut Vec<i32>) {
    let mut user_inp = String::new();

    println!("Enter the value to insert:");
    io::stdin()
            .read_line(&mut user_inp)
            .expect("Error reading input");
    let user_inp: i32 = user_inp.trim()
            .parse()
            .expect("Failed to parse");

    vec.push(user_inp);

    println!("Pushed Value: {}", user_inp);
}

fn pop_from_stack(vec: &mut Vec<i32>) {
    if vec.len() == 0 {
        println!("Stack is empty");
    } else {
        let value = vec.pop().unwrap();
        println!("Popped {}", value);
    }
}

fn peek_inside(vec: &Vec<i32>) {
    println!("Current Vector: {:?}", vec);
}
