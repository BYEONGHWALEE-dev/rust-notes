// 문제 q01 — 유형: 고쳐 보세요 | 난이도: ★★☆ | 관련 절: 13.1 클로저: 자신의 환경을 캡처하는 익명 함수
// 실행: rustc --edition 2021 q01_sort_by_key_fnmut.rs && ./q01_sort_by_key_fnmut
// 질문: 이 코드는 컴파일되지 않는다. 에러가 나는 줄과 이유를 적고,
//       "정렬하면서 비교에 쓰인 횟수를 기록한다"는 의도를 살리는 해법을 2가지 이상 제시하라.

#[derive(Debug)]
struct Task {
    name: String,
    priority: u32,
}

fn main() {
    let mut tasks = vec![
        Task { name: String::from("deploy"), priority: 3 },
        Task { name: String::from("review"), priority: 1 },
        Task { name: String::from("test"), priority: 2 },
    ];

    let label = String::from("key called");
    let mut log: Vec<String> = vec![];

    tasks.sort_by_key(|t| {
        log.push(label);
        t.priority
    });

    println!("{:#?}", tasks);
    println!("log len = {}", log.len());
}
