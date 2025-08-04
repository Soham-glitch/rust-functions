fn main() {

    // let y = {
    //     let x = 4;
    //     x + 1
    // };
    // println!("the value of y is {y}");
        
    // calling the function and assigning it to a variable
        let x=five(10); 
        println!("{x}");
}
   //c is a parameter with type i32 and it's returning some value of type i32 "->" returns something
fn five(c:i32) -> i32 { 
    //c*10 is an expression and doesn't include any ending semicolon
    c*10 
}
