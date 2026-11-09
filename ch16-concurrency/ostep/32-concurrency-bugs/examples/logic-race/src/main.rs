// OSTEP 32.2 Non-Deadlock Bugs — atomicity violation, order violation (그림 32.3~32.4의 Rust판)
// 두 버그 모두 data race가 아니므로 Rust는 컴파일을 허락한다. 대신 C처럼 UB(엉뚱한 메모리 읽기, segfault)가 아니라
// Option::unwrap/expect의 panic으로 "정의된 방식으로" 실패한다.
//
// 실행: cargo run -- atomicity        (버그: 대부분 panic)
//       cargo run -- atomicity-fixed
//       cargo run -- order            (버그: 대부분 panic)
//       cargo run -- order-fixed
use std::env;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

// --- atomicity violation: "검사"와 "사용" 사이에 락을 놓았다 (MySQL의 thd->proc_info 버그와 같은 꼴) ---
fn atomicity(fixed: bool) {
    let info: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(Some("running".to_string())));

    let i1 = Arc::clone(&info);
    let reader = thread::spawn(move || {
        if fixed {
            // 검사와 사용을 한 번 잡은 락 안에서
            let g = i1.lock().unwrap();
            if let Some(s) = g.as_ref() {
                thread::sleep(Duration::from_millis(20));
                println!("reader saw: {}", s);
            }
        } else {
            if i1.lock().unwrap().is_some() {
                // 여기서 락은 이미 풀렸다. 그 사이 다른 스레드가 None으로 바꿀 수 있다
                thread::sleep(Duration::from_millis(20));
                let s = i1.lock().unwrap().clone().unwrap(); // None이면 panic
                println!("reader saw: {}", s);
            }
        }
    });

    let i2 = Arc::clone(&info);
    let writer = thread::spawn(move || {
        thread::sleep(Duration::from_millis(10));
        *i2.lock().unwrap() = None;
    });

    writer.join().unwrap();
    match reader.join() {
        Ok(()) => println!("atomicity: ok"),
        Err(_) => println!("atomicity: reader thread panicked"),
    }
}

// --- order violation: "초기화가 먼저"라는 가정을 아무것도 보장하지 않는다 ---
fn order(fixed: bool) {
    if fixed {
        // 채널로 순서를 강제: 받기 전에는 진행할 수 없다(OSTEP의 CV + 상태 변수와 같은 역할)
        let (tx, rx) = mpsc::channel::<String>();
        let worker = thread::spawn(move || {
            let state = rx.recv().unwrap();
            println!("worker uses: {}", state);
        });
        thread::sleep(Duration::from_millis(10));
        tx.send("initialized".to_string()).unwrap();
        worker.join().unwrap();
        println!("order: ok");
    } else {
        let state: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
        let s = Arc::clone(&state);
        let worker = thread::spawn(move || {
            let g = s.lock().unwrap();
            let v = g.as_ref().expect("state not initialized yet"); // 초기화 전이면 panic
            println!("worker uses: {}", v);
        });
        thread::sleep(Duration::from_millis(10)); // main이 "늦게" 초기화
        // worker가 락을 쥔 채 panic했다면 Mutex가 poisoned 상태라 lock()이 Err를 돌려준다.
        // 여기서 unwrap하면 main까지 panic하므로 into_inner로 데이터를 꺼내 계속 진행한다.
        let mut g = state.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        *g = Some("initialized".to_string());
        drop(g);
        match worker.join() {
            Ok(()) => println!("order: ok"),
            Err(_) => println!("order: worker thread panicked"),
        }
    }
}

fn main() {
    match env::args().nth(1).as_deref() {
        Some("atomicity") => atomicity(false),
        Some("atomicity-fixed") => atomicity(true),
        Some("order") => order(false),
        Some("order-fixed") => order(true),
        _ => eprintln!("usage: logic-race <atomicity|atomicity-fixed|order|order-fixed>"),
    }
}
