// 문제 q06 — 유형: 구현(도전, 선택) | 난이도: ★★★ | OSTEP 8장 Multi-Level Feedback Queue (8.1–8.5)
// ※ 로드맵 범위 밖 선택 과제다. 1단계(Rust 1~10장 ↔ OSTEP 4~7장)를 끝낸 뒤 여유가 있을 때만 푼다.
//
// 질문: MLFQ를 Scheduler 구현으로 짜라. 규칙(OSTEP 8.6 요약):
//   Rule 1: 우선순위가 높은(level 숫자가 작은) 작업이 먼저 돈다.
//   Rule 2: 같은 level이면 RR로 돈다. → ready 순서상 앞쪽을 고르면 simulate가 RR 순서를 만들어 준다.
//   Rule 3: 처음 들어온 작업은 level 0(최고 우선순위).
//   Rule 4: 한 level에서 시간 할당량(allotment)을 다 쓰면 한 단계 내려간다(I/O로 CPU를 양보해도 사용량은 누적).
//           이 문제에서는 allotment = 그 level의 quantum으로 둔다.
//   Rule 5: 일정 주기(boost_period)마다 모든 작업을 level 0으로 올린다. boost_period = 0이면 boost하지 않는다.
// 단순화: 이 simulate는 slice 중간에 선점하지 않고 I/O도 없다. 그래서 Rule 4의 gaming 방지와 starvation은 재현되지 않는다.
// 힌트: 작업별 (level, used)를 HashMap<usize, (usize, u32)>에 둔다(키 = Job.id). pick_next가 고른 작업이 이번에
//       실제로 몇 단위 돌지는 min(남은 allotment, job.remaining)으로 미리 알 수 있으니 그 자리에서 used를 갱신한다.
// 확인: rustc --edition 2021 q06_mlfq_challenge.rs && ./q06_mlfq_challenge   ("ok"가 나오면 통과)
use std::collections::HashMap;

#[derive(Clone)]
struct Job {
    id: usize,
    name: String,
    arrival: u32,
    remaining: u32,
}

trait Scheduler {
    fn pick_next(&mut self, now: u32, ready: &[Job]) -> Option<(usize, u32)>;
}

struct Mlfq {
    quanta: Vec<u32>,  // level별 quantum(= allotment). quanta.len()이 level 수
    boost_period: u32, // 0이면 boost 안 함
    next_boost: u32,
    state: HashMap<usize, (usize, u32)>, // job id → (level, 이 level에서 쓴 시간)
}

impl Mlfq {
    fn new(quanta: Vec<u32>, boost_period: u32) -> Mlfq {
        Mlfq { quanta, boost_period, next_boost: boost_period, state: HashMap::new() }
    }
}

impl Scheduler for Mlfq {
    fn pick_next(&mut self, now: u32, ready: &[Job]) -> Option<(usize, u32)> {
        let _ = (now, ready, &self.quanta, self.boost_period, self.next_boost, &self.state);
        todo!()
    }
}

// 결과: 실행 구간 목록 (이름, 시작, 끝). 같은 작업이 이어서 돌면 한 구간으로 합친다.
fn simulate<S: Scheduler>(sched: &mut S, workload: &[Job]) -> Vec<(String, u32, u32)> {
    let n = workload.len();
    let mut next = 0;
    let mut ready: Vec<Job> = Vec::new();
    let mut timeline: Vec<(String, u32, u32)> = Vec::new();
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
        let mut merged = false;
        if let Some(last) = timeline.last_mut() {
            if last.0 == job.name && last.2 == t {
                last.2 = t + run;
                merged = true;
            }
        }
        if !merged {
            timeline.push((job.name.clone(), t, t + run));
        }
        t += run;
        job.remaining -= run;
        while next < n && workload[next].arrival <= t {
            ready.push(workload[next].clone());
            next += 1;
        }
        if job.remaining > 0 {
            ready.push(job);
        }
    }
    timeline
}

fn workload(spec: &[(&str, u32, u32)]) -> Vec<Job> {
    let mut v = Vec::new();
    for (id, (name, arrival, length)) in spec.iter().enumerate() {
        v.push(Job { id, name: name.to_string(), arrival: *arrival, remaining: *length });
    }
    v
}

fn show(timeline: &[(String, u32, u32)]) -> String {
    let mut parts = Vec::new();
    for (name, s, e) in timeline {
        parts.push(format!("{name}[{s},{e})"));
    }
    parts.join(" ")
}

fn main() {
    // OSTEP 그림 8.3 같은 상황: 긴 A가 바닥 level로 내려간 뒤 짧은 B가 도착하면 B가 먼저 끝난다(SJF 흉내).
    let w = workload(&[("A", 0, 200), ("B", 100, 20)]);
    assert_eq!(show(&simulate(&mut Mlfq::new(vec![10, 10, 10], 0), &w)), "A[0,100) B[100,120) A[120,220)");

    // 길이가 같은 세 작업이 함께 내려가면 RR(q=10)과 같다.
    let w = workload(&[("A", 0, 30), ("B", 0, 30), ("C", 0, 30)]);
    let tl = simulate(&mut Mlfq::new(vec![10, 10, 10], 0), &w);
    assert_eq!(tl.len(), 9);
    assert_eq!(tl[8], (String::from("C"), 80, 90));

    // 아래 level일수록 quantum이 길다(10, 20, 40). 짧은 B, C는 level 0에서 끝난다.
    let w = workload(&[("A", 0, 100), ("B", 0, 10), ("C", 0, 10)]);
    assert_eq!(show(&simulate(&mut Mlfq::new(vec![10, 20, 40], 0), &w)), "A[0,10) B[10,20) C[20,30) A[30,120)");

    // Rule 5: 50마다 boost. t=100에 A도 level 0으로 올라와 B와 번갈아 돈다.
    let w = workload(&[("A", 0, 200), ("B", 100, 20)]);
    assert_eq!(
        show(&simulate(&mut Mlfq::new(vec![10, 10, 10], 50), &w)),
        "A[0,100) B[100,110) A[110,120) B[120,130) A[130,220)"
    );
    println!("ok");
}
