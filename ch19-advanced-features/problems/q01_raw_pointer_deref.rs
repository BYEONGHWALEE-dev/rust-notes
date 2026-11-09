// 문제 q01 — 유형: 컴파일될까? | 난이도: ★☆☆ | 관련 절: 19.1 안전하지 않은 러스트 (원시 포인터 역참조하기)
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜? (에러가 나지 않는 줄도 이유를 말해 보라)
fn main() {
    let mut num = 5;

    let r1 = &num as *const i32;
    let r2 = &mut num as *mut i32;

    println!("r1 is: {}", *r1);

    unsafe {
        *r2 = 10;
        println!("r2 is: {}", *r2);
    }
}
