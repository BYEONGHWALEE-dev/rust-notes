# 20장 직접 출제 문제

네트워크 없이 확인할 수 있는 ThreadPool/Worker/채널 부분만 다룬다.
확인: `rustc problems/qNN_x.rs` (외부 crate 없음, 파일 하나로 컴파일). 정답은 `answers/qNN.md`.

| 번호 | 파일 | 주제 | 유형 | 난이도 |
|---|---|---|---|---|
| q01 | [q01_arc_receiver.rs](q01_arc_receiver.rs) | `Arc<Receiver>`만으로 워커 간 공유 | 컴파일될까? | ★★☆ |
| q02 | [q02_pool_result_order.rs](q02_pool_result_order.rs) | 워커 수와 결과 순서, `Drop`에서의 join | 출력 예측 | ★★★ |
| q03 | [q03_drop_move_out.rs](q03_drop_move_out.rs) | `Drop`에서 필드를 이동하기 | 고쳐 보세요 | ★★☆ |
| q04 | [q04_c_dangling_job.rs](q04_c_dangling_job.rs) | 스택 데이터를 가리키는 작업 vs `'static` 바운드 | C 대응 | ★★☆ |
