// 문제 q01 — 유형: 컴파일될까? | 난이도: ★☆☆ | OSTEP 4.4 Process States
// 질문: 컴파일될까? 안 된다면 몇 번째 줄에서 어떤 에러가? C의 switch로 같은 코드를 쓰면 어떻게 되나?
enum State {
    Running,
    Ready,
    Blocked,
}

fn can_use_cpu(s: State) -> bool {
    match s {
        State::Running => true,
        State::Ready => false,
    }
}

fn main() {
    println!("{}", can_use_cpu(State::Blocked));
}
