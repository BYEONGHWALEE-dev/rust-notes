// 과제 02 — 13.1 클로저: 자신의 환경을 캡처하는 익명 함수 (예제 13-6)
// 출발점: 예제 13-6 그대로. 지금은 컴파일되고 실행된다.
//
// TODO (두 실험을 따로 한다. 하나를 끝내면 원래대로 되돌린 뒤 다음 것을 한다):
//   실험 A. `thread::spawn(move || ...)`에서 `move`를 지우고 `cargo build`.
//           에러 코드, 에러 문구, 컴파일러가 제안하는 해결책을 기록한다.
//   실험 B. `move`는 그대로 두고, `.unwrap();` 다음 줄에
//           `println!("After thread: {:?}", list);`를 넣고 `cargo build`.
//           에러 코드와 "어디서 move 됐다"고 가리키는 위치를 기록한다.
//   마지막으로 두 에러가 각각 어떤 위험을 막는지 한 줄씩 적는다.

use std::thread;

fn main() {
    let list = vec![1, 2, 3];
    println!("Before defining closure: {:?}", list);

    thread::spawn(move || println!("From thread: {:?}", list))
        .join()
        .unwrap();
}
