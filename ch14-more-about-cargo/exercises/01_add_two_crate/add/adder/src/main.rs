// TODO: add_two::add_two 도 호출해서 결과를 함께 출력한다.

use add_one;

fn main() {
    let num = 10;
    println!("Hello, world! {num} plus one is {}!", add_one::add_one(num));
}
