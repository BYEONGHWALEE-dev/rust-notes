# 14장 연습 문제

실행: `.rs` 문제는 `rustc --edition 2021 qNN_x.rs && ./qNN_x`, `.md` 문제는 파일 머리의 안내대로 `cargo new`로 구조를 만들어 `cargo build`/`cargo test`로 확인한다. 정답은 `../answers/qNN.md`.

| 번호 | 파일 | 주제 | 유형 | 난이도 | 관련 절 |
|---|---|---|---|---|---|
| q01 | [q01_release_profiles.md](q01_release_profiles.md) | `dev`/`release` 프로필과 `opt-level` | 출력 예측 | ★☆☆ | 14.1 릴리즈 프로필을 통한 빌드 커스터마이징하기 |
| q02 | [q02_pub_use_reexport.rs](q02_pub_use_reexport.rs) | `pub use` 재내보내기와 import 경로 | 컴파일될까? | ★★☆ | 14.2 Crates.io에 크레이트 배포하기 |
| q03 | [q03_workspace_dependency.md](q03_workspace_dependency.md) | 작업공간 member 사이의 의존성 선언 | 고쳐 보세요 | ★★☆ | 14.3 카고 작업공간 |
| q04 | [q04_doc_tests.md](q04_doc_tests.md) | 문서 테스트의 개수와 크레이트 경로 | 출력 예측 | ★★☆ | 14.2 Crates.io에 크레이트 배포하기 |
