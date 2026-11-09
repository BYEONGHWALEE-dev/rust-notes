# 16장 직접 출제 문제

확인: `rustc problems/qNN_x.rs` (외부 crate 없음, 파일 하나로 컴파일). 정답은 `answers/qNN.md`.

| 번호 | 파일 | 주제 | 유형 | 난이도 |
|---|---|---|---|---|
| q01 | [q01_rc_into_thread.rs](q01_rc_into_thread.rs) | `Rc`를 `thread::spawn`에 넘기기 | 컴파일될까? | ★☆☆ |
| q02 | [q02_closure_without_move.rs](q02_closure_without_move.rs) | `move` 없는 클로저와 `join` | 컴파일될까? | ★★☆ |
| q03 | [q03_channel_order.rs](q03_channel_order.rs) | 여러 생산자 채널의 수신 순서와 종료 | 출력 예측 | ★★☆ |
| q04 | [q04_vec_push_from_threads.rs](q04_vec_push_from_threads.rs) | 여러 스레드에서 `Vec`에 push | 고쳐 보세요 | ★★☆ |
| q05 | [q05_c_shared_counter.rs](q05_c_shared_counter.rs) | pthread 공유 카운터 vs `move` 클로저 | C 대응 | ★★★ |
| q06 | [q06_c_unlock_on_early_return.rs](q06_c_unlock_on_early_return.rs) | 조기 return 시 락 해제 누락 vs `MutexGuard` | C 대응 | ★★☆ |
| q07 | [q07_arc_refcell.rs](q07_arc_refcell.rs) | `Arc<RefCell<T>>`와 `Sync` | 고쳐 보세요 | ★★☆ |
| q08 | [q08_lazy_spawn_join.rs](q08_lazy_spawn_join.rs) | 반복자 안의 spawn/join과 병렬성 | 출력 예측 | ★★★ |
