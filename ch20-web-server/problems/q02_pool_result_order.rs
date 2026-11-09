// 문제 q02 — 유형: 출력 예측 | 난이도: ★★★ | 관련 절: 20.2 execute 메서드 구현하기 / 20.3 우아한 종료와 정리
// 질문: 이 프로그램은 무엇을 출력할까? (3줄)
//       run(1)과 run(3)의 결과 순서가 각각 확정되는지도 설명하라.
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Job>>,
}

struct Worker {
    thread: Option<thread::JoinHandle<()>>,
}

impl ThreadPool {
    fn new(size: usize) -> ThreadPool {
        assert!(size > 0);
        let (sender, receiver) = mpsc::channel();
        let receiver = Arc::new(Mutex::new(receiver));
        let mut workers = Vec::with_capacity(size);
        for _ in 0..size {
            workers.push(Worker::new(Arc::clone(&receiver)));
        }
        ThreadPool {
            workers,
            sender: Some(sender),
        }
    }

    fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        let job = Box::new(f);
        self.sender.as_ref().unwrap().send(job).unwrap();
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.sender.take());
        for worker in &mut self.workers {
            if let Some(thread) = worker.thread.take() {
                thread.join().unwrap();
            }
        }
    }
}

impl Worker {
    fn new(receiver: Arc<Mutex<mpsc::Receiver<Job>>>) -> Worker {
        let thread = thread::spawn(move || loop {
            let message = receiver.lock().unwrap().recv();
            match message {
                Ok(job) => job(),
                Err(_) => break,
            }
        });
        Worker {
            thread: Some(thread),
        }
    }
}

fn run(pool_size: usize) -> Vec<i32> {
    let (result_tx, result_rx) = mpsc::channel();
    let pool = ThreadPool::new(pool_size);

    for i in 0..4 {
        let tx = result_tx.clone();
        pool.execute(move || {
            tx.send(i * 10).unwrap();
        });
    }

    drop(pool);
    drop(result_tx);
    result_rx.iter().collect()
}

fn main() {
    println!("{:?}", run(1));

    let mut results = run(3);
    results.sort();
    println!("{:?}", results);
    println!("{}", results.iter().sum::<i32>());
}
