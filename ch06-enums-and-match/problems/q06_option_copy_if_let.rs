// 문제 q06 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 6.2 match 제어 흐름 구조 (Option<T>를 이용하는 매칭), 6.3 if let을 사용한 간결한 제어 흐름
// 질문: 이 코드는 컴파일된다. 실행하면 무엇이 출력될까?
fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

fn main() {
    let a = plus_one(Some(5));
    let b = plus_one(None);
    let c = plus_one(plus_one(a));

    if let Some(v) = c {
        println!("c = {}", v);
    } else {
        println!("c 없음");
    }

    if let Some(v) = b {
        println!("b = {}", v);
    } else {
        println!("b 없음");
    }

    println!("{:?} {:?}", a, b);
}
