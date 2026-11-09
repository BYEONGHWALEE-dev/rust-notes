// 문제 q04 — 유형: C 대응 | 난이도: ★★☆ | 관련 절: 20.2 컴파일러 주도 개발을 사용하여 ThreadPool 구현하기 ('static 바운드)
// 질문: (1) 아래 C 코드의 submit_work는 어떤 버그가 있나?
//       (2) 같은 일을 하는 Rust 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
//
// /* C: void* 인수를 받는 작업 큐 기반 스레드 풀 */
// void pool_submit(struct pool *p, void (*fn)(void *), void *arg);  /* 큐에 넣고 바로 반환 */
//
// void print_sum(void *arg) {
//     int *data = arg;
//     printf("%d\n", data[0] + data[1] + data[2]);
// }
//
// void submit_work(struct pool *p) {
//     int data[3] = {1, 2, 3};
//     pool_submit(p, print_sum, data);
// }

use std::sync::{mpsc, Arc, Mutex};
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

struct ThreadPool {
    workers: Vec<thread::JoinHandle<()>>,
    sender: Option<mpsc::Sender<Job>>,
}

impl ThreadPool {
    fn new(size: usize) -> ThreadPool {
        let (sender, receiver) = mpsc::channel::<Job>();
        let receiver = Arc::new(Mutex::new(receiver));
        let mut workers = Vec::new();
        for _ in 0..size {
            let receiver = Arc::clone(&receiver);
            workers.push(thread::spawn(move || loop {
                let message = receiver.lock().unwrap().recv();
                match message {
                    Ok(job) => job(),
                    Err(_) => break,
                }
            }));
        }
        ThreadPool { workers, sender: Some(sender) }
    }

    fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        self.sender.as_ref().unwrap().send(Box::new(f)).unwrap();
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.sender.take());
        for handle in self.workers.drain(..) {
            handle.join().unwrap();
        }
    }
}

fn submit_work(pool: &ThreadPool) {
    let data = vec![1, 2, 3];
    pool.execute(|| {
        let sum: i32 = data.iter().sum();
        println!("{}", sum);
    });
}

fn main() {
    let pool = ThreadPool::new(2);
    submit_work(&pool);
}
