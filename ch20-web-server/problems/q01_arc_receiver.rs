// 문제 q01 — 유형: 컴파일될까? | 난이도: ★★☆ | 관련 절: 20.2 채널을 통해 스레드에 요청 보내기
// 질문: 여러 워커가 하나의 receiver를 나눠 쓰도록 Arc로 감쌌다. 이 코드는 컴파일될까?
//       안 된다면 몇 번째 줄에서 왜?
use std::sync::{mpsc, Arc};
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

fn main() {
    let (sender, receiver) = mpsc::channel::<Job>();
    let receiver = Arc::new(receiver);

    let mut workers = Vec::new();
    for id in 0..2 {
        let receiver = Arc::clone(&receiver);
        workers.push(thread::spawn(move || {
            while let Ok(job) = receiver.recv() {
                println!("worker {} got a job", id);
                job();
            }
        }));
    }

    sender.send(Box::new(|| println!("hello"))).unwrap();
    drop(sender);

    for worker in workers {
        worker.join().unwrap();
    }
}
