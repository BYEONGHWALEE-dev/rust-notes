// 문제 q04 — 유형: 고쳐 보세요 | 난이도: ★★☆ | 관련 절: 15.5 RefCell<T>와 내부 가변성 패턴
// 실행: rustc --edition 2021 q04_rc_mutation.rs && ./q04_rc_mutation
// 질문: 두 소유자(owner1, owner2)가 같은 계좌를 공유하고, owner1이 입금한 결과를
//       owner2에서 보고 싶다. 이 코드는 컴파일되지 않는다. 에러 줄과 이유를 적고,
//       "owner2에서 balance: 150이 보이도록" 고치는 방법을 2가지 이상 제시하라.

use std::rc::Rc;

#[derive(Debug)]
struct Account {
    balance: i32,
}

fn main() {
    let shared = Rc::new(Account { balance: 100 });
    let owner1 = Rc::clone(&shared);
    let owner2 = Rc::clone(&shared);

    owner1.balance += 50;

    println!("{:?}", owner2);
}
