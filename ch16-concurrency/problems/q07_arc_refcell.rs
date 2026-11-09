// 문제 q07 — 유형: 고쳐 보세요 | 난이도: ★★☆ | 관련 절: 16.4 Sync와 Send 트레이트 / 16.3 RefCell<T>/Rc<T>와 Mutex<T>/Arc<T> 간의 유사성
// 질문: Rc를 Arc로 바꿨으니 스레드 간에 공유할 수 있을 것 같다. 이 코드는 컴파일될까?
//       안 된다면 몇 번째 줄에서 왜 막히는지 설명하고, 해법을 2가지 이상 제시하라.
use std::cell::RefCell;
use std::sync::Arc;
use std::thread;

fn main() {
    let log = Arc::new(RefCell::new(Vec::new()));
    let mut handles = Vec::new();

    for i in 0..3 {
        let log = Arc::clone(&log);
        let handle = thread::spawn(move || {
            log.borrow_mut().push(i);
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("entries = {}", log.borrow().len());
}
