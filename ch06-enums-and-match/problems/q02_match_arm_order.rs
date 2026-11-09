// 문제 q02 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 6.2 match 제어 흐름 구조 (포괄 패턴과 _ 자리표시자)
// 질문: 이 코드는 컴파일된다(경고는 있을 수 있다). 실행하면 무엇이 출력될까? 컴파일러 경고가 있다면 무엇일까?
fn score(n: u8) -> u8 {
    match n {
        1 => 10,
        other => other * 2,
        6 => 100,
    }
}

fn main() {
    let rolls = [1, 6, 3];
    let mut total = 0;
    for r in rolls {
        total += score(r);
        match r {
            3 => println!("{}: 모자", r),
            _ => (),
        }
    }
    println!("total = {}", total);
}
