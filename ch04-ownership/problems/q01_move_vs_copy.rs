// 문제 q01 — 유형: 컴파일될까? | 난이도: ★☆☆ | 관련 절: 4.1 소유권이 뭔가요?
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
fn main() {
    let n1 = 5;
    let n2 = n1; // n1(i32 type) 값은 스택에만 저장되기 때문에 스택 복사가 일어남 -> 그래서 n1 의 값도 계속 유효, 속도도 빠름. Copy 트레이트를 구현했기때문에 스택 복사가 일어나는거임
    println!("{n1} {n2}"); // 그래서 여기서는 문제가 없음

    let s1 = String::from("hi"); // s1아 String(힙 버퍼 포함)의 소유자. String은 Copy 가 아님
    let s2 = s1; // s2가 지금 s1의 소유권을 물려 받음 -> s1은 더 이상 아무것도 가지고 있지 않음.
    println!("{s2}");
    println!("{s1}"); // 여기서 Compile 에러가 발생함.
}

fn main() {
    let n1 = 5;
    let n2 = n1;
    println!("{n1} {n2}");

    let s1 = String::from("hi");
    let s2 = &s1; // 참조자 생성

    println!("{s2}");
    println!("{s1}");
}
