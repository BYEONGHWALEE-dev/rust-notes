// 문제 q02 — 유형: 출력 예측 | 난이도: ★★☆ | OSTEP 4.4 그림 4.2 State Transitions
// 질문: (1) 출력 7줄을 예측하라.
//       (2) step()의 네 번째 갈래 `(_, Event::IoDone)`는 그림 4.2와 어긋난다. 어떤 잘못된 전이를 허용하나?
//           어떻게 고치면 그림 4.2와 같아지나?
#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    Ready,
    Running,
    Blocked,
}

#[derive(Debug, Clone, Copy)]
enum Event {
    Schedule,
    Deschedule,
    IoStart,
    IoDone,
}

fn step(s: State, e: Event) -> State {
    match (s, e) {
        (State::Ready, Event::Schedule) => State::Running,
        (State::Running, Event::Deschedule) => State::Ready,
        (State::Running, Event::IoStart) => State::Blocked,
        (_, Event::IoDone) => State::Ready,
        (other, _) => other,
    }
}

fn main() {
    let events = [
        Event::IoDone,
        Event::Schedule,
        Event::Schedule,
        Event::IoStart,
        Event::Deschedule,
        Event::IoDone,
        Event::Schedule,
    ];
    let mut s = State::Blocked;
    for e in events {
        let n = step(s, e);
        if n == s {
            println!("{:?}: {:?} (그대로)", e, s);
        } else {
            println!("{:?}: {:?} -> {:?}", e, s, n);
        }
        s = n;
    }
}
