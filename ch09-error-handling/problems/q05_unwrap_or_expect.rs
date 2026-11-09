// 문제 q05 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 9.2 Result로 복구 가능한 에러 처리하기 (unwrap과 expect), 9.1 panic!으로 복구 불가능한 에러 처리하기
// 질문: 이 코드는 컴파일된다. 실행하면 표준 출력과 표준 에러에 각각 무엇이 나올까? 종료 코드는?
fn main() {
    let inputs = ["3", "-1", "x", "7"];
    let mut sum = 0;
    for s in inputs {
        let n: i32 = s.parse().unwrap_or(0);
        sum += n;
        println!("{} -> {}", s, sum);
    }

    let strict: u32 = inputs[1].parse().expect("음수는 u32가 아님");
    println!("strict = {}", strict);
}
