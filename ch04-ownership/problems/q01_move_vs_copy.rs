// 문제 q01 — 유형: 컴파일될까? | 난이도: ★☆☆ | 관련 절: 4.1 소유권이 뭔가요?
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
fn main() {
    let n1 = 5;
    let n2 = n1; // 여기서 깊은 복사가 일어남. 왜냐하면 스칼라 변수이기 때문이다.
    println!("{n1} {n2}"); // 그래서 여기서는 문제가 없음

    let s1 = String::from("hi"); // 이거는 객체이기 때문에 s1이 지금 해당 String 의 소유값을 가지고 있음.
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
