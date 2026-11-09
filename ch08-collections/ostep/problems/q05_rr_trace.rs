// 문제 q05 — 유형: 구현 | 난이도: ★★☆ | OSTEP 7.7 Round Robin
// 질문: 모든 작업이 시각 0에 도착할 때 RR 스케줄을 계산하는 두 함수를 채워라.
//   rr_trace: time slice마다 실행된 작업 인덱스를 순서대로 담는다.
//   rr_completion: 각 작업의 완료 시각(작업 인덱스 순서)을 돌려준다.
//   VecDeque<usize>를 준비 큐로 쓴다. 남은 시간이 quantum보다 짧으면 남은 만큼만 돈다.
// 확인: rustc --edition 2021 q05_rr_trace.rs && ./q05_rr_trace   (assert가 모두 통과하면 "ok")
use std::collections::VecDeque;

fn rr_trace(lengths: &[u32], quantum: u32) -> Vec<usize> {
    let _ = (lengths, quantum, VecDeque::<usize>::new());
    todo!()
}

fn rr_completion(lengths: &[u32], quantum: u32) -> Vec<u32> {
    let _ = (lengths, quantum);
    todo!()
}

fn main() {
    assert_eq!(rr_trace(&[3, 1, 2], 1), vec![0, 1, 2, 0, 2, 0]);
    assert_eq!(rr_completion(&[3, 1, 2], 1), vec![6, 2, 5]);
    assert_eq!(rr_trace(&[3, 1, 2], 2), vec![0, 1, 2, 0]);
    assert_eq!(rr_completion(&[3, 1, 2], 2), vec![6, 3, 5]);
    // OSTEP 그림 7.7: 5초짜리 세 작업, slice 1
    assert_eq!(rr_completion(&[5, 5, 5], 1), vec![13, 14, 15]);
    println!("ok");
}
