// OSTEP 7.3 First In, First Out (FIFO) / 7.4 Shortest Job First (SJF), 그림 7.2·7.4
// 가정: 모든 작업이 시각 0에 도착하고(가정 2), 한 번 시작하면 끝까지 돈다(가정 3).
// 그래서 response time = 시작 시각, turnaround time = 완료 시각이다.
// 실행: cargo run
// Rust 8장 연결: Vec<Job>을 그대로 순서대로 돌리면 FIFO, 길이로 정렬한 뒤 돌리면 SJF.

#[derive(Debug, Clone)]
struct Job {
    name: String,
    length: u32,
}

struct Metrics {
    name: String,
    response: u32,
    turnaround: u32,
}

// 주어진 순서대로 하나씩 끝까지 실행한다. 정책의 차이는 "순서"뿐이다.
fn run_to_completion(order: &[Job]) -> Vec<Metrics> {
    let mut t = 0;
    let mut out = Vec::new();
    for job in order {
        let start = t;
        t += job.length;
        out.push(Metrics {
            name: job.name.clone(),
            response: start,
            turnaround: t,
        });
    }
    out
}

fn report(policy: &str, ms: &[Metrics]) {
    println!("== {policy} ==");
    let mut sum_r = 0;
    let mut sum_t = 0;
    for m in ms {
        println!("{}: response={} turnaround={}", m.name, m.response, m.turnaround);
        sum_r += m.response;
        sum_t += m.turnaround;
    }
    let n = ms.len() as f64;
    println!(
        "avg response={:.2} avg turnaround={:.2}",
        sum_r as f64 / n,
        sum_t as f64 / n
    );
}

fn main() {
    // 그림 7.2의 convoy effect: 긴 A가 앞에 있으면 짧은 B, C가 오래 기다린다.
    let jobs = vec![
        Job { name: String::from("A"), length: 100 },
        Job { name: String::from("B"), length: 10 },
        Job { name: String::from("C"), length: 10 },
    ];

    report("FIFO", &run_to_completion(&jobs));

    let mut sjf = jobs.clone();
    // sort_by_key의 |j| j.length는 클로저다(13장 미리 보기). 안정 정렬이라 B가 C보다 앞에 남는다.
    sjf.sort_by_key(|j| j.length);
    report("SJF", &run_to_completion(&sjf));
}
