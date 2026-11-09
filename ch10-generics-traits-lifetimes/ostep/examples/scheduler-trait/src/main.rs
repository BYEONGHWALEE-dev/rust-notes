// OSTEP 7.3–7.7 (FIFO, SJF, STCF, RR)를 trait 하나와 제네릭 시뮬레이터 하나로.
// Rust 10장 연결:
//   - 10.2 트레이트: 정책마다 다른 부분(다음 작업 고르기)만 trait Scheduler로 뽑는다. 메커니즘(시간 진행, 지표 계산)은 simulate 하나.
//     OSTEP의 "mechanism vs policy" 분리와 같은 생각이다.
//   - 10.1 제네릭: simulate<S: Scheduler>는 정책마다 따로 단형화(monomorphization)된다. C라면 함수 포인터 테이블을 넘겼을 것이다.
//   - 10.3 라이프타임: better_turnaround는 두 Report 중 하나의 참조를 돌려준다.
//   - std 트레이트 구현: Report에 fmt::Display를 구현해 println!("{}", report)로 찍는다.
// 실행: cargo run

use std::fmt;

#[derive(Debug, Clone)]
pub struct Job {
    pub id: usize, // workload 안의 위치. 결과를 모을 때 쓴다
    pub name: String,
    pub arrival: u32,
    pub length: u32,
    pub remaining: u32,
}

// workload는 도착 시각 순으로 준다.
pub fn make_workload(spec: &[(&str, u32, u32)]) -> Vec<Job> {
    let mut v = Vec::new();
    for (id, (name, arrival, length)) in spec.iter().enumerate() {
        v.push(Job {
            id,
            name: name.to_string(),
            arrival: *arrival,
            length: *length,
            remaining: *length,
        });
    }
    v
}

pub trait Scheduler {
    fn name(&self) -> String;

    /// ready: 도착했고 아직 안 끝난 작업들. 도착 순서이고, 시간을 다 쓰고 밀려난 작업은 맨 뒤에 붙는다.
    /// 반환: (ready 안의 위치, 이번에 최대 몇 단위 돌릴지). 작업이 남은 시간보다 적게 돌 일은 없다.
    /// &mut self인 이유: MLFQ처럼 작업별 상태를 기억하는 정책이 있기 때문이다.
    fn pick_next(&mut self, now: u32, ready: &[Job]) -> Option<(usize, u32)>;
}

pub struct Fifo;
pub struct Sjf;
pub struct Stcf;
pub struct RoundRobin {
    pub quantum: u32,
}

// ready에서 길이(use_remaining = false) 또는 남은 시간(true)이 가장 짧은 작업. 같으면 앞쪽.
fn shortest(ready: &[Job], use_remaining: bool) -> Option<usize> {
    let mut best: Option<usize> = None;
    for (i, job) in ready.iter().enumerate() {
        let key = if use_remaining { job.remaining } else { job.length };
        let better = match best {
            None => true,
            Some(b) => {
                let best_key = if use_remaining { ready[b].remaining } else { ready[b].length };
                key < best_key
            }
        };
        if better {
            best = Some(i);
        }
    }
    best
}

impl Scheduler for Fifo {
    fn name(&self) -> String {
        String::from("FIFO")
    }
    fn pick_next(&mut self, _now: u32, ready: &[Job]) -> Option<(usize, u32)> {
        if ready.is_empty() {
            None
        } else {
            Some((0, u32::MAX)) // 맨 앞을 끝까지
        }
    }
}

impl Scheduler for Sjf {
    fn name(&self) -> String {
        String::from("SJF")
    }
    fn pick_next(&mut self, _now: u32, ready: &[Job]) -> Option<(usize, u32)> {
        let i = shortest(ready, false)?;
        Some((i, u32::MAX)) // 비선점: 고르면 끝까지
    }
}

impl Scheduler for Stcf {
    fn name(&self) -> String {
        String::from("STCF")
    }
    fn pick_next(&mut self, _now: u32, ready: &[Job]) -> Option<(usize, u32)> {
        let i = shortest(ready, true)?;
        Some((i, 1)) // 매 tick 다시 고른다 = 선점
    }
}

impl Scheduler for RoundRobin {
    fn name(&self) -> String {
        format!("RR(q={})", self.quantum)
    }
    fn pick_next(&mut self, _now: u32, ready: &[Job]) -> Option<(usize, u32)> {
        if ready.is_empty() {
            None
        } else {
            Some((0, self.quantum))
        }
    }
}

pub struct JobReport {
    pub name: String,
    pub response: u32,
    pub turnaround: u32,
}

pub struct Report {
    pub policy: String,
    pub jobs: Vec<JobReport>,
    pub timeline: Vec<(String, u32, u32)>,
}

fn average<T: Copy + Into<f64>>(values: &[T]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut sum: f64 = 0.0;
    for &v in values {
        let x: f64 = v.into();
        sum += x;
    }
    sum / values.len() as f64
}

impl Report {
    pub fn avg_response(&self) -> f64 {
        let mut v = Vec::new();
        for j in &self.jobs {
            v.push(j.response);
        }
        average(&v)
    }
    pub fn avg_turnaround(&self) -> f64 {
        let mut v = Vec::new();
        for j in &self.jobs {
            v.push(j.turnaround);
        }
        average(&v)
    }
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "== {} ==", self.policy)?;
        if self.timeline.len() <= 8 {
            let mut parts = Vec::new();
            for (name, s, e) in &self.timeline {
                parts.push(format!("{name}[{s},{e})"));
            }
            writeln!(f, "timeline: {}", parts.join(" "))?;
        } else {
            writeln!(f, "timeline: {} segments", self.timeline.len())?;
        }
        write!(
            f,
            "avg response={:.2} avg turnaround={:.2}",
            self.avg_response(),
            self.avg_turnaround()
        )
    }
}

fn push_segment(timeline: &mut Vec<(String, u32, u32)>, name: &str, start: u32, end: u32) {
    if let Some(last) = timeline.last_mut() {
        if last.0 == name && last.2 == start {
            last.2 = end;
            return;
        }
    }
    timeline.push((name.to_string(), start, end));
}

// 메커니즘: 도착 처리, 실행, 선점 후 재삽입, 지표 계산. 정책은 S가 정한다.
pub fn simulate<S: Scheduler>(sched: &mut S, workload: &[Job]) -> Report {
    let n = workload.len();
    let mut next = 0; // 아직 도착 처리 안 한 첫 작업
    let mut ready: Vec<Job> = Vec::new();
    let mut first_run = vec![None; n];
    let mut done = vec![None; n];
    let mut timeline = Vec::new();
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
            t = workload[next].arrival; // CPU idle: 다음 도착까지 건너뛴다
            continue;
        }

        let (pos, max_run) = sched
            .pick_next(t, &ready)
            .expect("scheduler must pick a job when ready is not empty");
        assert!(max_run > 0, "time slice must be positive");

        let mut job = ready.remove(pos);
        let run = job.remaining.min(max_run);
        if first_run[job.id].is_none() {
            first_run[job.id] = Some(t);
        }
        push_segment(&mut timeline, &job.name, t, t + run);
        t += run;
        job.remaining -= run;

        // 실행 중에 도착한 작업을 먼저 큐에 넣고, 밀려난 작업은 그 뒤에 붙인다.
        while next < n && workload[next].arrival <= t {
            ready.push(workload[next].clone());
            next += 1;
        }
        if job.remaining == 0 {
            done[job.id] = Some(t);
        } else {
            ready.push(job);
        }
    }

    let mut jobs = Vec::new();
    for job in workload {
        let start: u32 = first_run[job.id].expect("every job runs");
        let end: u32 = done[job.id].expect("every job finishes");
        jobs.push(JobReport {
            name: job.name.clone(),
            response: start - job.arrival,
            turnaround: end - job.arrival,
        });
    }
    Report {
        policy: sched.name(),
        jobs,
        timeline,
    }
}

// 돌려주는 참조는 a 또는 b 중 하나이므로 둘 다 같은 'a 이상 살아 있어야 한다.
fn better_turnaround<'a>(a: &'a Report, b: &'a Report) -> &'a Report {
    if a.avg_turnaround() <= b.avg_turnaround() {
        a
    } else {
        b
    }
}

fn main() {
    let w1 = make_workload(&[("A", 0, 100), ("B", 0, 10), ("C", 0, 10)]);
    let w2 = make_workload(&[("A", 0, 100), ("B", 10, 10), ("C", 10, 10)]);

    for (title, w) in [("all arrive at 0", &w1), ("B, C arrive at 10", &w2)] {
        println!("##### {title}");
        println!("{}", simulate(&mut Fifo, w));
        println!("{}", simulate(&mut Sjf, w));
        println!("{}", simulate(&mut Stcf, w));
        println!("{}", simulate(&mut RoundRobin { quantum: 1 }, w));
        println!("{}", simulate(&mut RoundRobin { quantum: 10 }, w));
    }

    let sjf = simulate(&mut Sjf, &w2);
    let stcf = simulate(&mut Stcf, &w2);
    let best = better_turnaround(&sjf, &stcf);
    println!("##### better turnaround on late arrivals: {}", best.policy);
}
