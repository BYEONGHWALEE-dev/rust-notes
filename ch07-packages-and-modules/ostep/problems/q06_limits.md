<!-- 문제 q06 — 유형: 서술(비유의 한계) | 난이도: ★★★ | OSTEP 6.2 user/kernel mode, 6.3 timer interrupt -->
# q06 — "pub 경계 = 특권 경계" 비유는 어디서 깨지나

이 장 예제는 Rust 모듈 공개 범위를 user mode/kernel mode에 빗댄다. 다음에 짧게 답하라.

1. **언제** 검사하나? Rust의 private 검사와 CPU의 특권 명령 검사는 각각 컴파일 타임인가 런타임인가?
2. **누가** 지키나? 사용자가 Rust가 아닌 언어(또는 다른 컴파일러)로 만든 바이너리를 실행하면 Rust 모듈 경계는 무엇을 막아 주나?
3. 같은 Rust 프로그램 안에서도 `unsafe`와 raw pointer를 쓰면 private 필드의 값을 바꿀 수 있을까? 실제 OS에서 user 프로세스가 커널 메모리를 바꾸지 못하게 막는 것은 무엇인가? (힌트: mode bit, page table의 user/supervisor 비트 — OSTEP 18장 근처)
4. OSTEP 6.3의 핵심 질문 "프로세스가 협조하지 않을 때 OS가 어떻게 CPU를 되찾나". 모듈 공개 범위로 비유할 수 있는 것이 있나? 무한 루프를 도는 사용자 함수를 privacy가 멈출 수 있나?
5. 그럼에도 비유가 **맞는** 부분 두 가지를 들어라.
