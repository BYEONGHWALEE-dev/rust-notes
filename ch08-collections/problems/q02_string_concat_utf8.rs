// 문제 q02 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 8.2 문자열에 UTF-8 텍스트 저장하기
// 질문: 이 코드는 컴파일된다. 실행하면 무엇이 출력될까?
fn main() {
    let s1 = String::from("안녕");
    let s2 = String::from("hi");
    let s3 = s1 + "-" + &s2;

    println!("{}", s3);
    println!("{}", s2);
    println!("{}", s3.len());
    println!("{}", s3.chars().count());

    for b in "가a".bytes() {
        print!("{} ", b);
    }
    println!();
}
