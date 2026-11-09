// 문제 q02 — 유형: 컴파일될까? | 난이도: ★★★ | 관련 절: 12.4 테스트 주도 개발로 라이브러리 기능 개발하기
// 실행: rustc --edition 2021 q02_search_lifetime.rs && ./q02_search_lifetime
// 질문:
//   (1) 이 파일은 컴파일될까? 안 된다면 어느 줄에서 어떤 에러가 나는가?
//   (2) (1)의 에러를 책 예제 12-16과 같은 시그니처로 고쳤다고 하자.
//       그러면 main은 컴파일될까? 안 된다면 어느 줄에서 어떤 에러가 나는가?

fn search(query: &str, contents: &str) -> Vec<&str> {
    let mut results = Vec::new();

    for line in contents.lines() {
        if line.contains(query) {
            results.push(line);
        }
    }

    results
}

fn main() {
    let query = String::from("duct");
    let results;
    {
        let contents = String::from("Rust:\nsafe, fast, productive.\nPick three.");
        results = search(&query, &contents);
    }
    println!("{:?}", results);
}
