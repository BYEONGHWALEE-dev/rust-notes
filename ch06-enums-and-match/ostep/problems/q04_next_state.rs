// 문제 q04 — 유형: 구현 | 난이도: ★★☆ | OSTEP 4.4 그림 4.2, 4.5 그림 4.5(ZOMBIE)
// 질문: 그림 4.2에 "종료"를 더한 상태 기계를 구현하라. todo!()를 채워 main의 assert를 통과시켜라.
//   - next(s, e): 허용된 전이면 Some(새 상태), 아니면 None
//       Ready  --Schedule-->   Running
//       Running --Deschedule--> Ready
//       Running --IoStart-->    Blocked { dev }   (어느 장치를 기다리는지 기록)
//       Blocked{dev} --IoDone(d)--> Ready         (d == dev 일 때만! 다른 장치의 완료는 None)
//       Running --Exit(code)--> Zombie { code }
//   - label(s): "READY" / "RUNNING" / "BLOCKED" / "ZOMBIE"
// 힌트: match (s, e) { (State::Blocked { dev }, Event::IoDone(d)) => ... } 처럼 튜플로 매칭.
//       IoStart가 어느 장치인지는 Event::IoStart(dev)가 들고 온다.
// 확인: rustc --edition 2021 q04_next_state.rs && ./q04_next_state   → "ok"
#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    Ready,
    Running,
    Blocked { dev: u8 },
    Zombie { code: i32 },
}

#[derive(Debug, Clone, Copy)]
enum Event {
    Schedule,
    Deschedule,
    IoStart(u8),
    IoDone(u8),
    Exit(i32),
}

fn next(s: State, e: Event) -> Option<State> {
    todo!()
}

fn label(s: State) -> &'static str {
    todo!()
}

fn main() {
    const DISK: u8 = 1;
    const NET: u8 = 2;
    assert_eq!(next(State::Ready, Event::Schedule), Some(State::Running));
    assert_eq!(next(State::Running, Event::IoStart(DISK)), Some(State::Blocked { dev: DISK }));
    assert_eq!(next(State::Blocked { dev: DISK }, Event::IoDone(NET)), None);
    assert_eq!(next(State::Blocked { dev: DISK }, Event::IoDone(DISK)), Some(State::Ready));
    assert_eq!(next(State::Ready, Event::IoDone(DISK)), None);
    assert_eq!(next(State::Running, Event::Exit(3)), Some(State::Zombie { code: 3 }));
    assert_eq!(next(State::Zombie { code: 3 }, Event::Schedule), None);
    assert_eq!(label(State::Blocked { dev: NET }), "BLOCKED");
    assert_eq!(label(State::Zombie { code: 0 }), "ZOMBIE");
    println!("ok");
}
