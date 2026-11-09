// 문제 q02 — 유형: 컴파일될까? | 난이도: ★★☆ | 관련 절: 16.1 스레드를 이용하여 코드를 동시에 실행하기
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
//       (main이 join으로 스레드가 끝나기를 기다린 뒤에 name을 쓴다는 점도 고려해서 답하라.)
use std::thread;

fn main() {
    let name = String::from("ferris");

    let handle = thread::spawn(|| {
        println!("hello, {}", name);
    });

    handle.join().unwrap();
    println!("bye, {}", name);
}
