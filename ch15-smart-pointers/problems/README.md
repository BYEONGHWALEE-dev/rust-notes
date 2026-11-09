# 15장 연습 문제

실행: `rustc --edition 2021 qNN_x.rs && ./qNN_x` (rustc 기본 edition은 2015라서 `--edition 2021`을 꼭 붙인다. 컴파일 에러를 묻는 문제는 에러 메시지까지 확인한다). 정답은 `../answers/qNN.md`.

| 번호 | 파일 | 주제 | 유형 | 난이도 | 관련 절 |
|---|---|---|---|---|---|
| q01 | [q01_drop_order.rs](q01_drop_order.rs) | 변수·구조체 필드·섀도잉·`drop()`의 Drop 순서 | 출력 예측 | ★★☆ | 15.3 `Drop` 트레이트로 메모리 정리 코드 실행하기 |
| q02 | [q02_rc_strong_count.rs](q02_rc_strong_count.rs) | `Rc::strong_count` 추적 (clone, 이동, 대여) | 출력 예측 | ★★☆ | 15.4 `Rc<T>`, 참조 카운트 스마트 포인터 |
| q03 | [q03_deref_coercion.rs](q03_deref_coercion.rs) | 역참조 강제 변환과 `*`로 값 꺼내기 | 컴파일될까? | ★★★ | 15.2 `Deref` 트레이트로 스마트 포인터를 보통의 참조자처럼 취급하기 |
| q04 | [q04_rc_mutation.rs](q04_rc_mutation.rs) | `Rc<T>` 안의 값 바꾸기 | 고쳐 보세요 | ★★☆ | 15.5 `RefCell<T>`와 내부 가변성 패턴 |
| q05 | [q05_refcell_runtime_borrow.rs](q05_refcell_runtime_borrow.rs) | `RefCell<T>` 런타임 대여 검사와 패닉 | 출력 예측 | ★★★ | 15.5 `RefCell<T>`와 내부 가변성 패턴 |
| q06 | [q06_c_double_free.rs](q06_c_double_free.rs) | 공유 버퍼 double free (C) vs `Rc<T>` | C 대응 | ★★★ | 15.4 `Rc<T>`, 참조 카운트 스마트 포인터 |
| q07 | [q07_c_cycle_leak.rs](q07_c_cycle_leak.rs) | 순환 참조 누수 (C 수동 refcount) vs `Rc`/`Weak` | C 대응 | ★★★ | 15.6 순환 참조는 메모리 누수를 발생시킬 수 있습니다 |
| q08 | [q08_recursive_tree.rs](q08_recursive_tree.rs) | 재귀 타입과 간접 (`Box`/`Rc`/`Vec`) | 고쳐 보세요 | ★★☆ | 15.1 `Box<T>`를 사용하여 힙에 있는 데이터 가리키기 |
