// 문제 q07 — 유형: C 대응 | 난이도: ★★★ | 관련 절: 13.1 클로저: 자신의 환경을 캡처하는 익명 함수
// 실행: rustc --edition 2021 q07_c_callback_context.rs && ./q07_c_callback_context
// 질문: 아래 C 코드는 "콜백 함수 포인터 + void* context"로 클로저를 흉내 낸다.
//       (1) C 코드를 실행하면 어떤 버그가 생길 수 있는가?
//       (2) 같은 의도의 Rust 코드(아래 main.rs 부분)는 컴파일되는가? 안 된다면 에러와 이유는?
//       (3) Rust 코드를 의도대로 동작하게 고쳐 보라.
//
// ---- C 버전 ----
// #include <stdio.h>
// #include <string.h>
//
// typedef struct { size_t (*fn)(void *); void *ctx; } Callback;
//
// static size_t name_len(void *ctx) { return strlen((const char *)ctx); }
//
// Callback make_greeter(void) {
//     char name[] = "ferris";              /* make_greeter의 스택 프레임에 있음 */
//     Callback cb = { name_len, name };
//     return cb;
// }
//
// int main(void) {
//     Callback cb = make_greeter();
//     printf("%zu\n", cb.fn(cb.ctx));
//     return 0;
// }
// ---- 끝 ----

fn make_greeter() -> impl Fn() -> usize {
    let name = String::from("ferris");
    || name.len()
}

fn main() {
    let greeter = make_greeter();
    println!("{}", greeter());
}
