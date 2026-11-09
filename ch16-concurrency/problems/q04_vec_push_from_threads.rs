// 문제 q04 — 유형: 고쳐 보세요 | 난이도: ★★☆ | 관련 절: 16.3 공유 상태 동시성
// 질문: 각 스레드가 i * 10을 results에 넣고, 마지막에 results를 출력하려 한다.
//       이 코드는 컴파일되지 않는다. 어디서 왜 막히는지 설명하고, 서로 다른 방식의 해법을 2가지 이상 제시하라.
use std::thread;

fn main() {
    let mut results = Vec::new();
    let mut handles = Vec::new();

    for i in 0..3 {
        let handle = thread::spawn(move || {
            results.push(i * 10);
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("{:?}", results);
}
