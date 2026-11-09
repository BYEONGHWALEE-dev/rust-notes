# 20장. 최종 프로젝트: 멀티스레드 웹 서버 구축하기

## 절 목차

- [최종 프로젝트: 멀티스레드 웹 서버 구축하기](https://doc.rust-kr.org/ch20-00-final-project-a-web-server.html)
- [싱글스레드 웹 서버 구축하기](https://doc.rust-kr.org/ch20-01-single-threaded.html)
- [싱글스레드 서버를 멀티스레드 서버로 바꾸기](https://doc.rust-kr.org/ch20-02-multithreaded.html)
- [우아한 종료와 정리](https://doc.rust-kr.org/ch20-03-graceful-shutdown-and-cleanup.html)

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
| [listing-20-01](examples/listing-20-01) | 싱글스레드 웹 서버 구축하기 | 예제 20-1: 들어오는 스트림 수신 대기하기 및 스트림을 받았을 때 메시지 출력하기 | 출력 없음 |
| [listing-20-02](examples/listing-20-02) | 싱글스레드 웹 서버 구축하기 | 예제 20-2: `TcpStream`을 읽고 데이터 출력하기 | 출력 없음 |
| [listing-20-03](examples/listing-20-03) | 싱글스레드 웹 서버 구축하기 | 예제 20-3: 작은 HTTP 성공 응답을 스트림에 작성하기 | 출력 없음 |
| [listing-20-05](examples/listing-20-05) | 싱글스레드 웹 서버 구축하기 | 예제 20-4: 응답에 넣기 위한 샘플 HTML 파일 | 출력 없음 |
| [listing-20-06](examples/listing-20-06) | 싱글스레드 웹 서버 구축하기 | 예제 20-6: */* 에 대한 요청과 다른 요청을 다르게 처리하기 | 출력 없음 |
| [listing-20-07](examples/listing-20-07) | 싱글스레드 웹 서버 구축하기 | 예제 20-7: */* 이외의 요청이 들어올 때 상태 코드 404와 에러 페이지로 응답하기 | 출력 없음 |
| [listing-20-09](examples/listing-20-09) | 싱글스레드 웹 서버 구축하기 | 예제 20-9: 두 경우의 차이에 대한 코드만 담은 `if`와 `else` 블록으로 리팩터링하기 | 출력 없음 |
| [listing-20-10](examples/listing-20-10) | 싱글스레드 서버를 멀티스레드 서버로 바꾸기 | 예제 20-10: 5초 동안 슬립하여 느린 요청 시뮬레이션하기 | 출력 없음 |
| [listing-20-11](examples/listing-20-11) | 싱글스레드 서버를 멀티스레드 서버로 바꾸기 | 예제 20-11: 각 스트림마다 새 스레드 생성하기 | 출력 없음 |
| [listing-20-12](examples/listing-20-12) | 싱글스레드 서버를 멀티스레드 서버로 바꾸기 | 예제 20-12: 이상적인 `ThreadPool` 인터페이스 | 의도된 컴파일 에러 |
| [listing-20-13](examples/listing-20-13) | 싱글스레드 서버를 멀티스레드 서버로 바꾸기 | 예제 20-13: `size`가 0이면 패닉을 일으키도록 `ThreadPool::new` 구현하기 | 출력 없음 |
| [listing-20-14](examples/listing-20-14) | 싱글스레드 서버를 멀티스레드 서버로 바꾸기 | 예제 20-14: `ThreadPool`가 스레드를 담아둘 벡터 생성하기 | 출력 없음 |
| [listing-20-15](examples/listing-20-15) | 싱글스레드 서버를 멀티스레드 서버로 바꾸기 | 예제 20-15: 스레드를 직접 가지는 대신 `Worker` 인스턴스를 가지도록 `ThreadPool` 수정하기 | 출력 없음 |
| [listing-20-16](examples/listing-20-16) | 싱글스레드 서버를 멀티스레드 서버로 바꾸기 | 예제 20-16: `Job` 인스턴스를 보내는 채널의 송신자를 저장하도록 `ThreadPool` 수정하기 | 출력 없음 |
| [listing-20-17](examples/listing-20-17) | 싱글스레드 서버를 멀티스레드 서버로 바꾸기 | 예제 20-17: 워커에게 수신자 넘기기 | 의도된 컴파일 에러 |
| [listing-20-18](examples/listing-20-18) | 싱글스레드 서버를 멀티스레드 서버로 바꾸기 | 예제 20-18: `Arc`와 `Mutex`를 사용하여 여러 워커 간에 수신자 공유하기 | 출력 없음 |
| [listing-20-19](examples/listing-20-19) | 싱글스레드 서버를 멀티스레드 서버로 바꾸기 | 예제 20-19: 각 클로저를 담는 `Box`에 대한 `Job` 타입 별칭을 만들어서 이 작업을 채널로 보내기 | 출력 없음 |
| [listing-20-20](examples/listing-20-20) | 싱글스레드 서버를 멀티스레드 서버로 바꾸기 | 예제 20-20: 워커의 스레드에서 작업을 받아서 실행하기 | 출력 없음 |
| [listing-20-21](examples/listing-20-21) | 싱글스레드 서버를 멀티스레드 서버로 바꾸기 | 예제 20-21: `while let`을 사용한 `Worker::new`의 대체 구현 | 출력 없음 |
| [listing-20-22](examples/listing-20-22) | 우아한 종료와 정리 | 예제 20-22: 스레드 풀이 스코프 밖으로 벗어날 때 각 스레드 조인하기 | 의도된 컴파일 에러 |
| [listing-20-23](examples/listing-20-23) | 우아한 종료와 정리 | 예제 20-23: 워커 스레드를 조인하기 전에 명시적으로 `sender` 버리기 | 출력 없음 |
| [listing-20-24](examples/listing-20-24) | 우아한 종료와 정리 | 예제 20-24: `recv`가 에러를 반환한 경우 명시적으로 루프 벗어나기 | 출력 없음 |
| [listing-20-25](examples/listing-20-25) | 우아한 종료와 정리 | 예제 20-25: 두 개의 요청을 처리한 후 루프를 벗어나는 것으로 서버 종료하기 | 출력 없음 |
| [no-listing-01-define-threadpool-struct](examples/no-listing-01-define-threadpool-struct) | 싱글스레드 서버를 멀티스레드 서버로 바꾸기 |  | 의도된 컴파일 에러 |
| [no-listing-02-impl-threadpool-new](examples/no-listing-02-impl-threadpool-new) | 싱글스레드 서버를 멀티스레드 서버로 바꾸기 |  | 의도된 컴파일 에러 |
| [no-listing-03-define-execute](examples/no-listing-03-define-execute) | 싱글스레드 서버를 멀티스레드 서버로 바꾸기 |  | 정상 |
| [no-listing-04-update-worker-definition](examples/no-listing-04-update-worker-definition) | 우아한 종료와 정리 |  | 의도된 컴파일 에러 |
| [no-listing-05-fix-worker-new](examples/no-listing-05-fix-worker-new) | 우아한 종료와 정리 |  | 출력 없음 |
| [no-listing-06-fix-threadpool-drop](examples/no-listing-06-fix-threadpool-drop) | 우아한 종료와 정리 |  | 출력 없음 |
| [no-listing-07-final-code](examples/no-listing-07-final-code) | 우아한 종료와 정리 |  | 출력 없음 |

## 3줄 요약

1. 
2. 
3. 
