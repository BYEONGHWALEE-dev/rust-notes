# 16장. 겁 없는 동시성

## 절 목차

- [겁 없는 동시성](https://doc.rust-kr.org/ch16-00-concurrency.html)
- [스레드를 이용하여 코드를 동시에 실행하기](https://doc.rust-kr.org/ch16-01-threads.html)
- [메시지 패싱을 사용하여 스레드 간 데이터 전송하기](https://doc.rust-kr.org/ch16-02-message-passing.html)
- [공유 상태 동시성](https://doc.rust-kr.org/ch16-03-shared-state.html)
- [`Sync`와 `Send` 트레이트를 이용한 확장 가능한 동시성](https://doc.rust-kr.org/ch16-04-extensible-concurrency-sync-and-send.html)

## 공부 순서

1. PDF(또는 위 링크)로 절을 읽는다.
2. `examples/`의 예제를 보지 말고 먼저 직접 타이핑해 본다. 막히면 비교한다.
3. `exercises/`(책 과제)와 `problems/`(연습 문제)를 푼다.
4. `answers/`로 채점하고, 틀린 이유를 `notes/`에 남긴다.
5. 아래 3줄 요약을 채운다.

## 예제 목록

실행: `cd examples/<이름> && cargo run` (라이브러리 예제는 `cargo test`, 에러 예제는 `cargo build`로 에러 메시지 확인). 책에 나온 실제 출력은 각 폴더의 `output.txt`에 있다.

| 예제 | 절 | 설명 | 결과 |
|---|---|---|---|
| [listing-16-01](examples/listing-16-01) | 스레드를 이용하여 코드를 동시에 실행하기 | 예제 16-1: 메인 스레드에서 무언가를 출력하는 동안 다른 것을 출력하는 새로운 스레드 생성하기 | 출력 없음 |
| [listing-16-02](examples/listing-16-02) | 스레드를 이용하여 코드를 동시에 실행하기 | 예제 16-2: `thread::spawn`으로부터 `JoinHandle`을 저장하여 스레드가 완전히 실행되는 것을 보장하기 | 출력 없음 |
| [listing-16-03](examples/listing-16-03) | 스레드를 이용하여 코드를 동시에 실행하기 | 예제 16-3: 메인 스레드에서 생성된 벡터에 대한 다른 스레드에서의 사용 시도 | 의도된 컴파일 에러 |
| [listing-16-04](examples/listing-16-04) | 스레드를 이용하여 코드를 동시에 실행하기 | 예제 16-4: `v`를 버리는 메인 스레드로부터 `v`에 대한 참조자를 캡처하려 하는 클로저를 갖는 스레드 | 출력 없음 |
| [listing-16-05](examples/listing-16-05) | 스레드를 이용하여 코드를 동시에 실행하기 | 예제 16-5: `move` 키워드를 이용하여 클로저가 사용하는 값의 소유권을 갖도록 강제하기 | 출력 없음 |
| [listing-16-06](examples/listing-16-06) | 메시지 패싱을 사용하여 스레드 간 데이터 전송하기 | 예제 16-6: 채널을 생성하여 각 절반을 `tx`와 `rx`에 할당하기 | 출력 없음 |
| [listing-16-07](examples/listing-16-07) | 메시지 패싱을 사용하여 스레드 간 데이터 전송하기 | 예제 16-7: `tx`를 생성된 스레드로 이동시키고 ‘hi’를 보내기 | 출력 없음 |
| [listing-16-08](examples/listing-16-08) | 메시지 패싱을 사용하여 스레드 간 데이터 전송하기 | 예제 16-8: 메인 스레드에서 ‘hi’ 값을 받아 출력하기 | 출력 없음 |
| [listing-16-09](examples/listing-16-09) | 메시지 패싱을 사용하여 스레드 간 데이터 전송하기 | 예제 16-9: `val`을 채널로 보낸 뒤 이에 대한 사용 시도 | 의도된 컴파일 에러 |
| [listing-16-10](examples/listing-16-10) | 메시지 패싱을 사용하여 스레드 간 데이터 전송하기 | 예제 16-10: 여러 메시지를 보내고 각각마다 멈추기 | 출력 없음 |
| [listing-16-11](examples/listing-16-11) | 메시지 패싱을 사용하여 스레드 간 데이터 전송하기 | 예제 16-11: 여러 개의 생산자로부터 여러 메시지 보내기 | 출력 없음 |
| [listing-16-12](examples/listing-16-12) | 공유 상태 동시성 | 예제 16-12: 간소화를 위해 싱글스레드 컨텍스트에서 `Mutex<T>`의 API 탐색하기 | 출력 없음 |
| [listing-16-13](examples/listing-16-13) | 공유 상태 동시성 | 예제 16-13: `Mutex<T>`에 의해 보호되는 카운터를 각자 증가시키는 10개의 스레드 | 의도된 컴파일 에러 |
| [listing-16-14](examples/listing-16-14) | 공유 상태 동시성 | 예제 16-14: `Rc<T>`를 사용하여 여러 스레드가 `Mutex<T>`를 소유할 수 있도록 하는 시도 | 의도된 컴파일 에러 |
| [listing-16-15](examples/listing-16-15) | 공유 상태 동시성 | 예제 16-15: `Arc<T>`를 사용하여 `Mutex<T>`를 감싸서 여러 스레드 사이에서 소유권을 공유할 수 있도록 하기 | 출력 없음 |
| [no-listing-01-join-too-early](examples/no-listing-01-join-too-early) | 스레드를 이용하여 코드를 동시에 실행하기 |  | 출력 없음 |
| [no-listing-02-no-loop-to-understand-error](examples/no-listing-02-no-loop-to-understand-error) | (본문 미참조) |  | 출력 없음 |
| [output-only-01-move-drop](examples/output-only-01-move-drop) | 스레드를 이용하여 코드를 동시에 실행하기 |  | 의도된 컴파일 에러 |

## OSTEP 연결

- OSTEP 26~32 Concurrency — race, thread API, locks(spinlock 직접 만들기), CV, semaphore, 동시성 버그
- 자료: [ostep/](ostep/) (README, 예제, 문제·정답, Homework)
- 이 장 Rust 공부가 끝난 뒤 같은 세션 흐름(범위 → 설명 → 문제 3~4개 → 피드백 → 3줄 요약)으로 진행한다.

## 3줄 요약

1. 
2. 
3. 
