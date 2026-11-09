// 문제 q03 — 유형: 고쳐 보세요 | 난이도: ★★☆ | 관련 절: 20.3 ThreadPool에 대한 Drop 트레이트 구현하기
// 질문: 풀이 버려질 때 sender를 닫고 모든 워커를 join하려 한다. 이 코드는 컴파일되지 않는다.
//       에러가 나는 줄을 모두 찾아 이유를 설명하고, 해법을 2가지 이상 제시하라. 고친 뒤의 출력은?
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

struct Worker {
    id: usize,
    thread: thread::JoinHandle<()>,
}

struct ThreadPool {
    workers: Vec<Worker>,
    sender: mpsc::Sender<u32>,
}

impl ThreadPool {
    fn new(size: usize) -> ThreadPool {
        let (sender, receiver) = mpsc::channel::<u32>();
        let receiver = Arc::new(Mutex::new(receiver));
        let mut workers = Vec::new();
        for id in 0..size {
            let receiver = Arc::clone(&receiver);
            let thread = thread::spawn(move || loop {
                let message = receiver.lock().unwrap().recv();
                match message {
                    Ok(_n) => {}
                    Err(_) => break,
                }
            });
            workers.push(Worker { id, thread });
        }
        ThreadPool { workers, sender }
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.sender);
        for worker in &mut self.workers {
            println!("Shutting down worker {}", worker.id);
            worker.thread.join().unwrap();
        }
    }
}

fn main() {
    let pool = ThreadPool::new(2);
    pool.sender.send(1).unwrap();
    pool.sender.send(2).unwrap();
}
