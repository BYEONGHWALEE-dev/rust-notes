// 과제 01 — 13.1 클로저: 자신의 환경을 캡처하는 익명 함수 (예제 13-5)
// 출발점: 예제 13-5 그대로. 지금은 컴파일되고 실행된다.
//
// TODO:
//   1. 먼저 그대로 `cargo run` 해서 출력을 확인한다.
//   2. `let mut borrows_mutably = ...;` 줄과 `borrows_mutably();` 줄 사이에
//      `list`를 출력하는 `println!`을 한 줄 넣는다.
//   3. `cargo build`로 어떤 에러가 나오는지, 에러가 가리키는 줄 세 곳(가변 대여 시작,
//      불변 대여, 가변 대여가 다시 쓰이는 곳)이 각각 어디인지 기록한다.
//   4. `println!`을 `borrows_mutably();` 호출 뒤로 옮기면 왜 다시 컴파일되는지 설명해 본다.

fn main() {
    let mut list = vec![1, 2, 3];
    println!("Before defining closure: {:?}", list);

    let mut borrows_mutably = || list.push(7);

    borrows_mutably();
    println!("After calling closure: {:?}", list);
}
