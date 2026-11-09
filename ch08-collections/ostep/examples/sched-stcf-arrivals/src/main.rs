// OSTEP 7.4 SJF (그림 7.4: 늦게 도착한 짧은 작업) / 7.5 STCF (그림 7.5)
// 가정 2(동시 도착)와 가정 3(끝까지 실행)을 푼다: B, C가 A보다 10 늦게 도착한다.
// 비선점(non-preemptive) SJF는 A가 끝날 때까지 기다리고,
// 선점(preemptive) STCF는 매 tick마다 남은 시간이 가장 짧은 작업을 고른다.
// 실행: cargo run

#[derive(Clone)]
struct Job {
    name: String,
    arrival: u32,
    length: u32,
    remaining: u32,
    first_run: Option<u32>,
    done: Option<u32>,
}

fn workload() -> Vec<Job> {
    let mut v = Vec::new();
    for (name, arrival, length) in [("A", 0, 100), ("B", 10, 10), ("C", 10, 10)] {
        v.push(Job {
            name: String::from(name),
            arrival,
            length,
            remaining: length,
            first_run: None,
            done: None,
        });
    }
    v
}

fn all_done(jobs: &[Job]) -> bool {
    for j in jobs {
        if j.remaining > 0 {
            return false;
        }
    }
    true
}

// 시각 t에 도착해 있고 덜 끝난 작업 중 remaining이 가장 작은 것. 같으면 앞 인덱스.
fn pick_shortest(jobs: &[Job], t: u32) -> Option<usize> {
    let mut pick: Option<usize> = None;
    for i in 0..jobs.len() {
        let j = &jobs[i];
        if j.arrival <= t && j.remaining > 0 {
            let better = match pick {
                None => true,
                Some(p) => j.remaining < jobs[p].remaining,
            };
            if better {
                pick = Some(i);
            }
        }
    }
    pick
}

// (작업 인덱스, 시작, 끝) 구간 목록. 같은 작업이 이어서 돌면 구간을 늘린다.
fn push_segment(timeline: &mut Vec<(usize, u32, u32)>, i: usize, start: u32, end: u32) {
    if let Some(last) = timeline.last_mut() {
        if last.0 == i && last.2 == start {
            last.2 = end;
            return;
        }
    }
    timeline.push((i, start, end));
}

fn sjf_nonpreemptive(jobs: &mut [Job]) -> Vec<(usize, u32, u32)> {
    let mut t = 0;
    let mut timeline = Vec::new();
    while !all_done(jobs) {
        match pick_shortest(jobs, t) {
            None => t += 1, // 도착한 작업이 없으면 CPU는 논다(idle)
            Some(i) => {
                let job = &mut jobs[i];
                job.first_run = Some(t);
                let start = t;
                t += job.remaining;
                job.remaining = 0;
                job.done = Some(t);
                push_segment(&mut timeline, i, start, t);
            }
        }
    }
    timeline
}

fn stcf(jobs: &mut [Job]) -> Vec<(usize, u32, u32)> {
    let mut t = 0;
    let mut timeline = Vec::new();
    while !all_done(jobs) {
        match pick_shortest(jobs, t) {
            None => t += 1,
            Some(i) => {
                // 1 tick만 돌리고 다시 고른다 = 매 timer interrupt마다 선점 기회
                let job = &mut jobs[i];
                if job.first_run.is_none() {
                    job.first_run = Some(t);
                }
                job.remaining -= 1;
                if job.remaining == 0 {
                    job.done = Some(t + 1);
                }
                push_segment(&mut timeline, i, t, t + 1);
                t += 1;
            }
        }
    }
    timeline
}

fn report(policy: &str, jobs: &[Job], timeline: &[(usize, u32, u32)]) {
    println!("== {policy} ==");
    let mut line = String::new();
    for (i, s, e) in timeline {
        line.push_str(&format!("{}[{},{}) ", jobs[*i].name, s, e));
    }
    println!("timeline: {}", line.trim_end());
    let mut sum_r = 0;
    let mut sum_t = 0;
    for j in jobs {
        let r = j.first_run.unwrap() - j.arrival;
        let tt = j.done.unwrap() - j.arrival;
        println!("{}: arrival={} length={} response={} turnaround={}", j.name, j.arrival, j.length, r, tt);
        sum_r += r;
        sum_t += tt;
    }
    let n = jobs.len() as f64;
    println!("avg response={:.2} avg turnaround={:.2}", sum_r as f64 / n, sum_t as f64 / n);
}

fn main() {
    let mut a = workload();
    let tl = sjf_nonpreemptive(&mut a);
    report("SJF (non-preemptive)", &a, &tl);

    let mut b = workload();
    let tl = stcf(&mut b);
    report("STCF (preemptive)", &b, &tl);
}
