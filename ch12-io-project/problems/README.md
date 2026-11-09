# 12장 연습 문제

실행: `cd problems && rustc --edition 2021 qNN_x.rs && ./qNN_x` (각 파일 머리 주석의 `// 실행:` 줄을 따른다. 파일·인수 대신 코드 안의 문자열/`Vec<String>`을 쓴다.) 정답은 `../answers/qNN.md`.

| 번호 | 파일 | 주제 | 유형 | 난이도 | 관련 절 |
|---|---|---|---|---|---|
| q01 | [q01_move_out_of_args.rs](q01_move_out_of_args.rs) | `&[String]`에서 원소를 이동하려는 `Config::build` | 고쳐 보세요 | ★★☆ | 12.3 모듈성과 에러 처리 향상을 위한 리팩터링 |
| q02 | [q02_search_lifetime.rs](q02_search_lifetime.rs) | `search`의 라이프타임 누락과 호출부의 수명 | 컴파일될까? | ★★★ | 12.4 테스트 주도 개발로 라이브러리 기능 개발하기 |
| q03 | [q03_exit_and_stderr.rs](q03_exit_and_stderr.rs) | `unwrap_or_else` + `process::exit`, 표준 출력/에러 리디렉션 | 출력 예측 | ★★☆ | 12.3 모듈성과 에러 처리 향상을 위한 리팩터링 / 12.6 표준 출력 대신 표준 에러로 에러 메시지 작성하기 |
| q04 | [q04_dangling_search_results.rs](q04_dangling_search_results.rs) | 검색 결과 포인터와 버퍼 해제 (C use-after-free) | C 대응 | ★★★ | 12.4 테스트 주도 개발로 라이브러리 기능 개발하기 |
