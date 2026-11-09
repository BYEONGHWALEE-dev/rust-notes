// OSTEP 7.2 Scheduling Metrics (turnaround), 7.6 response time, 7장 Homework의 wait time
// 지표(metric)마다 계산식만 다르고 "평균 내기", "가장 나쁜 작업 찾기"는 같다 → 계산식을 trait로 뽑는다.
// Rust 10장 연결:
//   - trait의 기본 구현(default method): describe
//   - 트레이트 바운드: fn average_of<M: Metric>(...)
//   - 라이프타임: worst<'a>는 입력 슬라이스 안의 요소 참조를 돌려준다. metric 참조와는 관계없다.
// 실행: cargo run

struct JobReport {
    name: String,
    arrival: u32,
    length: u32,
    first_run: u32,
    completion: u32,
}

trait Metric {
    fn name(&self) -> &str;
    fn value(&self, r: &JobReport) -> u32;

    fn describe(&self) -> String {
        format!("{} (lower is better)", self.name())
    }
}

struct Turnaround;
struct Response;
struct Wait;

impl Metric for Turnaround {
    fn name(&self) -> &str {
        "turnaround"
    }
    fn value(&self, r: &JobReport) -> u32 {
        r.completion - r.arrival
    }
}

impl Metric for Response {
    fn name(&self) -> &str {
        "response"
    }
    fn value(&self, r: &JobReport) -> u32 {
        r.first_run - r.arrival
    }
}

impl Metric for Wait {
    fn name(&self) -> &str {
        "wait"
    }
    // 준비 큐에서 기다린 총시간 = turnaround - 실제 실행 시간
    fn value(&self, r: &JobReport) -> u32 {
        Turnaround.value(r) - r.length
    }
}

fn average_of<M: Metric>(metric: &M, reports: &[JobReport]) -> f64 {
    let mut sum = 0;
    for r in reports {
        sum += metric.value(r);
    }
    sum as f64 / reports.len() as f64
}

// 반환 참조는 reports에서만 나온다. 그래서 'a는 reports에만 붙는다(metric에는 붙이지 않는다).
fn worst<'a, M: Metric>(metric: &M, reports: &'a [JobReport]) -> Option<&'a JobReport> {
    let mut worst: Option<&JobReport> = None;
    for r in reports {
        let replace = match worst {
            None => true,
            Some(w) => metric.value(r) > metric.value(w),
        };
        if replace {
            worst = Some(r);
        }
    }
    worst
}

fn print_metric<M: Metric>(metric: &M, reports: &[JobReport]) {
    let w = worst(metric, reports).expect("reports is not empty");
    println!(
        "{}: avg={:.2} worst={}({})",
        metric.describe(),
        average_of(metric, reports),
        w.name,
        metric.value(w)
    );
}

fn main() {
    // STCF로 A(0에 도착, 100), B·C(10에 도착, 10)를 돌린 결과 (OSTEP 그림 7.5)
    let reports = vec![
        JobReport { name: String::from("A"), arrival: 0, length: 100, first_run: 0, completion: 120 },
        JobReport { name: String::from("B"), arrival: 10, length: 10, first_run: 10, completion: 20 },
        JobReport { name: String::from("C"), arrival: 10, length: 10, first_run: 20, completion: 30 },
    ];
    print_metric(&Turnaround, &reports);
    print_metric(&Response, &reports);
    print_metric(&Wait, &reports);
}
