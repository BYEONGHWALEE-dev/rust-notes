// 문제 q05 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 4.1 소유권이 뭔가요? > 변수와 데이터 간 상호작용 방식
// 질문: 이 코드는 컴파일된다. 실행하면 무엇이 출력될까?
fn main() {
    let mut a = String::from("ab");
    let b = a.clone();
    a.push_str("c"); // abc
    let c = a; // a 의 소유권이 c 로 넘어감
    let a = String::from("x"); // a를 다시 선언

    let t = (1, 2); // tuple 생성
    let u = t; // tuple은 내부의 값에 따라 Copy가 다르다. 얘는 uszie 이기 때문에 스택에만 있음

    println!("{a} {b} {c}"); // x ab abc
    println!("{} {}", t.0, u.1); // 1 2
}
