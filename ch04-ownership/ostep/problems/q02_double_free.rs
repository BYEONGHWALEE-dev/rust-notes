// 문제 q02 — 유형: 컴파일될까?(C 대응) | 난이도: ★☆☆ | OSTEP 14.4 Freeing Memory Repeatedly
// 질문: C의 `free(p); free(p);`에 대응하는 코드다. 컴파일될까? 안 된다면 몇 번째 줄에서 무슨 에러가 나는가?
//       Rust에서 "같은 힙 블록을 두 번 해제"가 safe 코드로는 불가능한 이유를 한 문장으로 적어라.
fn release(s: String) {
    // 컴파일되지 않는다. 이유는
    // p 에서 release 함수에서 s 로 소유권을 넘겨줌 -> 그리고 없어짐 -> 그다음 release가 사용할 p 는 없다.
    println!("release: {s}");
}

fn main() {
    let p = String::from("block");
    release(p);
    release(p);
}
