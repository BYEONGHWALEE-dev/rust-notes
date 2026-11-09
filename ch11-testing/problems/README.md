# 11장 연습 문제

실행: `cd problems && rustc --edition 2021 --test qNN_x.rs && ./qNN_x` (각 파일 머리 주석의 `// 실행:` 줄을 따른다. q06은 일반 빌드도 함께 쓴다.) 정답은 `../answers/qNN.md`.

| 번호 | 파일 | 주제 | 유형 | 난이도 | 관련 절 |
|---|---|---|---|---|---|
| q01 | [q01_should_panic_and_result.rs](q01_should_panic_and_result.rs) | `should_panic(expected)`와 `Result` 테스트의 통과/실패 | 출력 예측 | ★★☆ | 11.1 테스트 작성 방법 |
| q02 | [q02_assert_eq_needs_debug.rs](q02_assert_eq_needs_debug.rs) | `assert_eq!`가 요구하는 트레이트 | 고쳐 보세요 | ★☆☆ | 11.1 테스트 작성 방법 |
| q03 | [q03_private_fn_test.rs](q03_private_fn_test.rs) | 비공개 함수를 테스트할 수 있는 위치 | 컴파일될까? | ★★☆ | 11.3 테스트 조직화 |
| q04 | [q04_captured_output.rs](q04_captured_output.rs) | 출력 캡처와 `--show-output` | 출력 예측 | ★★☆ | 11.2 테스트 실행 방법 제어하기 |
| q05 | [q05_filter_and_ignore.rs](q05_filter_and_ignore.rs) | 이름 필터, `#[ignore]`, `--ignored` | 출력 예측 | ★★☆ | 11.2 테스트 실행 방법 제어하기 |
| q06 | [q06_assert_side_effect.rs](q06_assert_side_effect.rs) | C `assert`/`NDEBUG`와 Rust `assert!`, `#[cfg(test)]` | C 대응 | ★★★ | 11.1 테스트 작성 방법 / 11.3 테스트 조직화 |
