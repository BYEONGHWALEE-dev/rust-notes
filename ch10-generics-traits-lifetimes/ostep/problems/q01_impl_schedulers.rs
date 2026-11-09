// 문제 q01 — 유형: 구현 | 난이도: ★★☆ | OSTEP 7.4 SJF, 7.7 Round Robin / Rust 10.2 트레이트
// 질문: trait Scheduler와 제네릭 simulate는 주어졌다. Fifo 구현을 참고해 Sjf와 RoundRobin의 pick_next를 채워라.
//   - pick_next는 (ready 안의 위치, 이번에 최대 몇 단위 돌릴지)를 돌려준다. ready가 비면 None.
//   - SJF는 비선점이다: 길이(length)가 가장 짧은 작업(같으면 앞쪽)을 골라 끝까지 돌린다.
//   - RR은 맨 앞 작업을 quantum만큼 돌린다. 덜 끝난 작업을 큐 뒤로 보내는 일은 simulate가 한다.
// 확인: rustc --edition 2021 q01_impl_schedulers.rs && ./q01_impl_schedulers   ("ok"가 나오면 통과)

#[derive(Clone)]
struct Job {
    id: usize,
    arrival: u32,
    length: u32,
    remaining: u32,
}

trait Scheduler {
    fn pick_next(&mut self, now: u32, ready: &[Job]) -> Option<(usize, u32)>;
}

struct Fifo;
struct Sjf;
struct RoundRobin {
    quantum: u32,
}

impl Scheduler for Fifo {
    fn pick_next(&mut self, _now: u32, ready: &[Job]) -> Option<(usize, u32)> {
        if ready.is_empty() {
            None
        } else {
            Some((0, u32::MAX))
        }
    }
}

impl Scheduler for Sjf {
    fn pick_next(&mut self, _now: u32, ready: &[Job]) -> Option<(usize, u32)> {
        let _ = ready;
        todo!()
    }
}

impl Scheduler for RoundRobin {
    fn pick_next(&mut self, _now: u32, ready: &[Job]) -> Option<(usize, u32)> {
        let _ = (ready, self.quantum);
        todo!()
    }
}

// (작업 길이 목록, 도착 시각 목록) → (평균 response, 평균 turnaround). 도착 시각 순으로 준다.
fn simulate<S: Scheduler>(sched: &mut S, arrivals: &[u32], lengths: &[u32]) -> (f64, f64) {
    let n = lengths.len();
    let mut workload = Vec::new();
    for i in 0..n {
        workload.push(Job { id: i, arrival: arrivals[i], length: lengths[i], remaining: lengths[i] });
    }
    let mut next = 0;
    let mut ready: Vec<Job> = Vec::new();
    let mut first_run: Vec<Option<u32>> = vec![None; n];
    let mut done: Vec<u32> = vec![0; n];
    let mut t: u32 = 0;
    loop {
        while next < n && workload[next].arrival <= t {
            ready.push(workload[next].clone());
            next += 1;
        }
        if ready.is_empty() {
            if next == n {
                break;
            }
            t = workload[next].arrival;
            continue;
        }
        let (pos, max_run) = sched.pick_next(t, &ready).expect("must pick");
        let mut job = ready.remove(pos);
        let run = job.remaining.min(max_run);
        if first_run[job.id].is_none() {
            first_run[job.id] = Some(t);
        }
        t += run;
        job.remaining -= run;
        while next < n && workload[next].arrival <= t {
            ready.push(workload[next].clone());
            next += 1;
        }
        if job.remaining == 0 {
            done[job.id] = t;
        } else {
            ready.push(job);
        }
    }
    let mut sum_r = 0;
    let mut sum_t = 0;
    for job in &workload {
        sum_r += first_run[job.id].unwrap() - job.arrival;
        sum_t += done[job.id] - job.arrival;
    }
    (sum_r as f64 / n as f64, sum_t as f64 / n as f64)
}

fn check<S: Scheduler>(sched: &mut S, arrivals: &[u32], lengths: &[u32], expected: &str) {
    let (r, t) = simulate(sched, arrivals, lengths);
    let got = format!("{r:.2} {t:.2}");
    assert_eq!(got, expected);
}

fn main() {
    check(&mut Fifo, &[0, 0, 0], &[100, 10, 10], "70.00 110.00");
    check(&mut Sjf, &[0, 0, 0], &[100, 10, 10], "10.00 50.00");
    check(&mut Sjf, &[0, 10, 10], &[100, 10, 10], "63.33 103.33");
    check(&mut RoundRobin { quantum: 1 }, &[0, 0, 0], &[5, 5, 5], "1.00 14.00");
    check(&mut RoundRobin { quantum: 10 }, &[0, 10, 10], &[100, 10, 10], "3.33 50.00");
    println!("ok");
}
