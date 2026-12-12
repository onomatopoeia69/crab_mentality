// TODO: Fix the function body without changing the signature.
fn square(num: i32) -> i32 {
    num * num
}

fn main() {
    let answer = square(3);
    let sum = sumofitself(2);

    println!("The square of 3 is {answer}");
    println!("The sum of 2 itself is {sum}")
}

fn sumofitself(num:i32) -> i32 {
 
    num + num

}