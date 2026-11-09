# 13장 연습 문제

실행: `rustc --edition 2021 qNN_x.rs && ./qNN_x` (컴파일 에러를 묻는 문제는 `rustc`의 에러 메시지까지 확인한다). 정답은 `../answers/qNN.md`.

| 번호 | 파일 | 주제 | 유형 | 난이도 | 관련 절 |
|---|---|---|---|---|---|
| q01 | [q01_sort_by_key_fnmut.rs](q01_sort_by_key_fnmut.rs) | `sort_by_key`에 넘긴 클로저와 `FnMut` | 고쳐 보세요 | ★★☆ | 13.1 클로저: 자신의 환경을 캡처하는 익명 함수 |
| q02 | [q02_lazy_map.rs](q02_lazy_map.rs) | 소비하지 않은 `map` | 출력 예측 | ★☆☆ | 13.2 반복자로 일련의 아이템들 처리하기 |
| q03 | [q03_adapter_order.rs](q03_adapter_order.rs) | `filter`/`map` 체인의 실행 순서 | 출력 예측 | ★★☆ | 13.2 반복자로 일련의 아이템들 처리하기 |
| q04 | [q04_iter_into_iter.rs](q04_iter_into_iter.rs) | `iter` / `iter_mut` / `into_iter`와 소유권 | 컴파일될까? | ★★☆ | 13.2 반복자로 일련의 아이템들 처리하기 |
| q05 | [q05_disjoint_capture.rs](q05_disjoint_capture.rs) | 구조체 필드 하나만 캡처하는 클로저 (edition 차이) | 컴파일될까? | ★★★ | 13.1 클로저: 자신의 환경을 캡처하는 익명 함수 |
| q06 | [q06_move_copy.rs](q06_move_copy.rs) | `move` 클로저와 `Copy` 타입 | 출력 예측 | ★★☆ | 13.1 클로저: 자신의 환경을 캡처하는 익명 함수 |
| q07 | [q07_c_callback_context.rs](q07_c_callback_context.rs) | 콜백 함수 포인터 + `void*` context vs 클로저 반환 | C 대응 | ★★★ | 13.1 클로저: 자신의 환경을 캡처하는 익명 함수 |
