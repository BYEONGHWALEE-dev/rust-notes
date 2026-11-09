# 20장 책 과제

각 과제 디렉토리에서 `cargo run`(테스트는 `cargo test`). 모범 답안은 `answers/exercises_NN.md`.
시작 코드를 복사하면 `src/main.rs`의 `use hello::ThreadPool;`이 동작하도록 package 이름을 `hello`로 두었다. 웹 서버를 실행하는 과제는 `hello.html`, `404.html`도 함께 복사한다.

| 번호 | 디렉토리 | 관련 절 | 시작 코드 |
|---|---|---|---|
| 01 | [01_pool_build_result](01_pool_build_result) | 20.2 `new`에서 스레드 개수 검증하기 | examples/listing-20-13 복사 |
| 02 | [02_worker_struct](02_worker_struct) | 20.2 `Worker` 구조체 | examples/listing-20-14 복사 (답: listing-20-15) |
| 03 | [03_more_docs](03_more_docs) | 20.3 개선 아이디어 | examples/no-listing-07-final-code 복사 |
| 04 | [04_pool_tests](04_pool_tests) | 20.3 개선 아이디어 | examples/no-listing-07-final-code 복사 |
| 05 | [05_robust_error_handling](05_robust_error_handling) | 20.3 개선 아이디어 | examples/no-listing-07-final-code 복사 |
| 06 | [06_other_tasks](06_other_tasks) | 20.3 개선 아이디어 | examples/no-listing-07-final-code의 lib.rs 복사 |

## 01 `ThreadPool::build` (20.2 "new에서 스레드 개수 검증하기")

> 여기처럼 `assert!` 매크로를 추가하는 대신, 예제 12-9의 I/O
> 프로젝트에서 `Config::build`를 구현할 때처럼 `new`를 `build`로
> 변경하고 `Result`를 반환할 수도 있습니다. 하지만 지금의 경우에는
> 스레드 없이 스레드 풀을 생성하려고 하면 복구할 수 없는 에러가 발생한다고
> 결정했습니다. 도전할 마음이 있다면 다음과 같은 시그니처를 가진 `build`라는
> 이름의 함수를 작성해서 `new` 함수와 비교해 보세요:
>
> `pub fn build(size: usize) -> Result<ThreadPool, PoolCreationError> {`

## 02 `Worker` 직접 구현 (20.2 "`ThreadPool`에서 스레드로 코드의 전송을 담당하는 `Worker` 구조체")

> 도전해 보고 싶다면 예제 20-15의 코드를 살펴보기 전에 이러한 변경
> 사항을 직접 구현해 보세요.

(그 앞에 나오는 네 단계는 과제 디렉토리의 `src/lib.rs` 주석에 옮겨 두었다.)

## 03~06 개선 아이디어 (20.3 끝)

> 여기에 더 많은 작업을 할 수도 있습니다! 이 프로젝트를 계속 개선하고 싶으시다면,
> 몇 가지 아이디어를 소개합니다:
>
> * `ThreadPool`과 그 공개 메서드에 문서를 더 추가해 보세요.
> * 라이브러리 기능에 대한 테스트를 추가해 보세요.
> * `unwrap` 호출을 좀 더 견고한 에러 처리 형태로 바꿔보세요.
> * `ThreadPool`을 사용하여 웹 요청을 처리하는 것 말고 다른 작업을 수행해 보세요.
> * [crates.io](https://crates.io/)에서 스레드 풀 크레이트를 찾아보고 이
>   크레이트를 사용하여 비슷한 웹 서버를 구현해 보세요. 그런 다음 이 API와
>   견고함을 우리가 구현한 스레드 풀과 비교해 보세요.

| 아이디어 | 과제 |
|---|---|
| 문서 추가 | 03 |
| 테스트 추가 | 04 |
| `unwrap` → 견고한 에러 처리 | 05 |
| 웹 요청 외의 작업 | 06 |
| crates.io 스레드 풀 크레이트로 구현·비교 | 디렉토리 없음 (외부 crate가 필요해 의존성 없음 규칙과 맞지 않음. 별도 프로젝트에서 해 본다) |

## 디렉토리로 만들지 않은 제안

- 20.2 "스레드 풀로 처리량 개선하기": "포크/조인 (fork/join) 모델, 싱글스레드 비동기 I/O 모델 또는 멀티스레드 비동기 I/O 모델 ... 다른 솔루션에 대한 자세한 내용을 읽고 구현을 시도해 볼 수 있습니다" — 조사·읽기 중심 제안이라 notes/에 정리하는 것으로 대신한다.
- 20.1, 20.2의 "브라우저로 요청해 보세요", "`cargo doc --open`으로 확인해 보세요" 같은 관찰 제안은 과제 03과 예제 실행으로 다룬다.
