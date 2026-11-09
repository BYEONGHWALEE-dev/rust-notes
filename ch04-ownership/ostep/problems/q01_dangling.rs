// 문제 q01 — 유형: 컴파일될까?(C 대응) | 난이도: ★☆☆ | OSTEP 14.4 Freeing Memory Before You Are Done With It
// 질문: 아래 C 코드는 경고 없이 컴파일되고, 해제된 메모리를 읽는다(dangling pointer).
//         int *p;
//         { int *buf = malloc(sizeof(int)); *buf = 42; p = buf; free(buf); }
//         printf("%d\n", *p);
//       같은 모양의 Rust 코드는 컴파일될까? 안 된다면 몇 번째 줄에서, 어떤 에러 코드로? 이유는?
fn main() {
    let r;
    {
        let buf = String::from("42");
        r = &buf;
    }
    println!("{r}");
}
