# 09장 연습 문제

확인: `rustc --edition 2021 problems/qNN_x.rs` (edition을 생략하면 2015로 컴파일된다. 이 장 문제는 결과가 같지만 2021을 권장). 정답은 `answers/qNN.md`.

| 번호 | 주제 | 유형 | 난이도 |
|---|---|---|---|
| [q01](q01_question_mark_in_main.rs) | `()`를 반환하는 `main`에서 `?` | 컴파일될까? | ★☆☆ |
| [q02](q02_question_mark_flow.rs) | `?`의 조기 반환 흐름 (`Result`, `Option`) | 출력 예측 | ★★★ |
| [q03](q03_question_mark_error_type.rs) | `?`와 `From` 에러 변환 | 고쳐 보세요 | ★★☆ |
| [q04](q04_c_ignored_error.rs) | `atoi` 에러 무시 vs `Result` | C 대응 | ★★☆ |
| [q05](q05_unwrap_or_expect.rs) | `unwrap_or`와 `expect` panic 메시지 | 출력 예측 | ★★☆ |
| [q06](q06_question_mark_option_in_result.rs) | `Result` 함수에서 `Option`에 `?` | 고쳐 보세요 | ★★★ |
