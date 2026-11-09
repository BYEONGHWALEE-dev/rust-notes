// OSTEP 7.7 Round Robin, 그림 7.6·7.7
// 준비 큐(run queue)를 VecDeque로 둔다: 앞에서 꺼내 time slice만큼 돌리고, 덜 끝났으면 뒤에 다시 넣는다.
// 모든 작업은 시각 0에 도착한다고 가정한다(arrival = 0이라 response = 첫 실행 시각).
// 실행: cargo run
// Rust 8장 연결: VecDeque는 8장 본문에는 없지만 std::collections에 있는 양쪽 끝 큐다.
//   Vec::remove(0)은 O(n)이지만 VecDeque::pop_front()는 O(1)이라 큐에 맞는다.

use std::collections::VecDeque;

struct Job {
    name: String,
    length: u32,
    remaining: u32,
    first_run: Option<u32>,
    done: Option<u32>,
}

fn round_robin(workload: &[(&str, u32)], quantum: u32, show_trace: bool) {
    let mut jobs: Vec<Job> = Vec::new();
    for (name, len) in workload {
        jobs.push(Job {
            name: name.to_string(),
            length: *len,
            remaining: *len,
            first_run: None,
            done: None,
        });
    }

    // 큐에는 Job 자체가 아니라 jobs의 인덱스를 넣는다. 소유권은 jobs Vec 하나가 갖는다.
    let mut ready: VecDeque<usize> = VecDeque::new();
    for i in 0..jobs.len() {
        ready.push_back(i);
    }

    println!("RR quantum={quantum}");
    let mut t = 0;
    while let Some(i) = ready.pop_front() {
        let job = &mut jobs[i];
        if job.first_run.is_none() {
            job.first_run = Some(t);
        }
        let run = job.remaining.min(quantum);
        if show_trace {
            println!("  [{:>3}, {:>3}) {}", t, t + run, job.name);
        }
        t += run;
        job.remaining -= run;
        if job.remaining == 0 {
            job.done = Some(t);
        } else {
            ready.push_back(i);
        }
    }

    let mut sum_r = 0;
    let mut sum_t = 0;
    let mut sum_w = 0;
    for job in &jobs {
        let response = job.first_run.unwrap();
        let turnaround = job.done.unwrap();
        sum_r += response;
        sum_t += turnaround;
        sum_w += turnaround - job.length; // 준비 큐에서 기다린 시간
    }
    let n = jobs.len() as f64;
    println!(
        "  avg response={:.2} avg turnaround={:.2} avg wait={:.2}",
        sum_r as f64 / n,
        sum_t as f64 / n,
        sum_w as f64 / n
    );
}

fn main() {
    let workload = [("A", 100), ("B", 10), ("C", 10)];
    round_robin(&workload, 1, false);
    round_robin(&workload, 10, true);
    // quantum이 가장 긴 작업보다 길면 RR은 FIFO와 같아진다.
    round_robin(&workload, 100, false);
}
