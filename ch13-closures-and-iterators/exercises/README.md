# 13장 책 과제

원문에서 독자에게 직접 해 보라고 한 과제를 모았다. 모범 답안은 `../answers/exercises_NN.md`에 있다.

| 번호 | 폴더 | 과제 | 관련 절 |
|---|---|---|---|
| 01 | [01_closure_println_mut_borrow](01_closure_println_mut_borrow) | 예제 13-5의 클로저 정의와 호출 사이에 `println!` 넣고 에러 보기 | 13.1 클로저: 자신의 환경을 캡처하는 익명 함수 |
| 02 | [02_thread_move_closure](02_thread_move_closure) | 예제 13-6에서 `move` 제거 / 클로저 정의 뒤 `list` 사용하고 에러 보기 | 13.1 클로저: 자신의 환경을 캡처하는 익명 함수 |
| 03 | [03_search_case_insensitive_iter](03_search_case_insensitive_iter) | `search_case_insensitive`를 반복자 어댑터로 바꾸기 | 13.3 I/O 프로젝트 개선하기 |

## 01. 클로저 정의와 호출 사이에 `println!` 넣기

> 클로저 정의와 호출 사이에는 출력을 위한 불변 대여가 허용되지 않는데, 이는 가변 대여가 있을 때는 다른 대여가 허용되지 않기 때문입니다. `println!`을 추가해서 어떤 에러가 나오는지 시도해 보세요!

- 출발점: 예제 13-5 (`list`를 가변 참조로 캡처하는 `borrows_mutably` 클로저)
- 할 일: `borrows_mutably` 정의와 호출 사이에 `list`를 출력하는 `println!`을 넣고, 에러 코드와 에러가 가리키는 세 위치를 기록한다.
- 실행: `cd 01_closure_println_mut_borrow && cargo build`

## 02. 스레드 클로저에서 `move` 빼기 / 이동 뒤 사용하기

> `move` 키워드를 제거하거나 클로저가 정의된 이후 메인 스레드에서 `list`를 사용하면  어떤 컴파일러 에러를 얻게 되는지 시도해 보세요!

- 출발점: 예제 13-6 (`thread::spawn(move || ...)`)
- 할 일: 실험 A(`move` 제거)와 실험 B(`move` 유지 + 클로저 정의 뒤 `list` 출력)를 따로 해서 두 에러를 비교한다.
- 실행: `cd 02_thread_move_closure && cargo build`

## 03. `search_case_insensitive`를 반복자로

> 마찬가지로 `search_case_insensitive`도 반복자 메서드들을 사용하도록 동일한 변경을 해보셔도 좋습니다.

- 출발점: 예제 13-22 (`search`만 반복자 어댑터로 바뀐 minigrep). 패키지 이름이 `minigrep`이 아니라서 `main.rs`의 크레이트 경로만 바꿔 두었다.
- 할 일: `search_case_insensitive`에서 `results` 벡터와 `for` 루프를 없애고 `lines` / `filter` / `collect`로 다시 쓴다.
- 실행: `cd 03_search_case_insensitive_iter && cargo test && IGNORE_CASE=1 cargo run -- to poem.txt`
