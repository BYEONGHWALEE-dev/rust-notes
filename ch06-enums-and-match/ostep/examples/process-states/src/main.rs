// OSTEP 4.4 Process States, 그림 4.2 (Running / Ready / Blocked와 네 가지 전이)
// 상태를 enum으로, 전이 규칙을 (상태, 사건) 튜플에 대한 match로 표현한다.
// 실행: cargo run

#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    Running,
    Ready,
    Blocked,
}

#[derive(Debug, Clone, Copy)]
enum Event {
    Schedule,   // Ready -> Running   (OS가 골라서 CPU를 준다)
    Deschedule, // Running -> Ready   (OS가 CPU를 빼앗는다)
    IoInitiate, // Running -> Blocked (디스크 읽기 등을 시작)
    IoDone,     // Blocked -> Ready   (I/O 완료. 바로 Running이 아니라 Ready로)
}

/// 그림 4.2의 화살표 네 개. 화살표가 없는 조합은 None.
fn next(state: State, ev: Event) -> Option<State> {
    match (state, ev) {
        (State::Ready, Event::Schedule) => Some(State::Running),
        (State::Running, Event::Deschedule) => Some(State::Ready),
        (State::Running, Event::IoInitiate) => Some(State::Blocked),
        (State::Blocked, Event::IoDone) => Some(State::Ready),
        _ => None,
    }
}

fn main() {
    let states = [State::Running, State::Ready, State::Blocked];
    let events = [
        Event::Schedule,
        Event::Deschedule,
        Event::IoInitiate,
        Event::IoDone,
    ];

    println!("그림 4.2 전이표 (허용된 것만):");
    for s in states {
        for e in events {
            if let Some(n) = next(s, e) {
                println!("  {:?} --{:?}--> {:?}", s, e, n);
            }
        }
    }

    println!();
    println!("시나리오: 한 프로세스가 받는 사건들");
    let script = [
        Event::Schedule,
        Event::IoInitiate,
        Event::Schedule, // Blocked인데 스케줄? 불가능
        Event::IoDone,
        Event::Schedule,
        Event::Deschedule,
    ];
    let mut s = State::Ready;
    for e in script {
        match next(s, e) {
            Some(n) => {
                println!("  {:?} + {:?} = {:?}", s, e, n);
                s = n;
            }
            None => println!("  {:?} + {:?} = 불가능한 전이, 상태 유지", s, e),
        }
    }
}
