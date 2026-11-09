// 문제 q07 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 19.4 고급 함수와 클로저 (함수 포인터)
// 질문: 이 프로그램은 컴파일될까? 된다면 무엇을 출력할까? (4줄)
#[derive(Debug)]
enum Status {
    Value(u32),
    Stop,
}

fn add_one(x: i32) -> i32 {
    x + 1
}

fn do_twice(f: fn(i32) -> i32, arg: i32) -> i32 {
    f(arg) + f(arg)
}

fn main() {
    println!("{}", do_twice(add_one, 5));
    println!("{}", do_twice(|x| x * 3, 4));

    let words: Vec<String> = vec![10, 20].iter().map(ToString::to_string).collect();
    println!("{:?}", words);

    let mut statuses: Vec<Status> = (1u32..=3).map(Status::Value).collect();
    statuses.push(Status::Stop);
    println!("{:?}", statuses);
}
