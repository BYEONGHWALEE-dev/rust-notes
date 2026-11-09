// 문제 q06 — 유형: C 대응 | 난이도: ★★☆ | 관련 절: 7.2 모듈을 정의하여 스코프 및 공개 여부 제어하기, 7.3 (구조체, 열거형 공개하기)
// 질문: C에서는 헤더에 struct 정의를 공개하면 누구나 필드를 직접 바꿀 수 있다.
//   C:  /* account.h */ struct balance { unsigned amount; };
//       /* main.c */    b.amount = 1000000;   /* withdraw()의 잔액 검사를 우회 */
// (1) 이 Rust 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
// (2) C에서 같은 불변식(잔액은 deposit/withdraw로만 바뀐다)을 지키려면 보통 어떻게 하고, 무엇이 약점인가?
mod account {
    pub struct Balance {
        amount: u32,
    }

    impl Balance {
        pub fn new() -> Balance {
            Balance { amount: 0 }
        }

        pub fn deposit(&mut self, x: u32) {
            self.amount += x;
        }

        pub fn withdraw(&mut self, x: u32) -> bool {
            if x > self.amount {
                return false;
            }
            self.amount -= x;
            true
        }

        pub fn amount(&self) -> u32 {
            self.amount
        }
    }
}

fn main() {
    let mut b = account::Balance::new();
    b.deposit(100);
    b.amount = 1_000_000;
    println!("{}", b.withdraw(500));
    println!("{}", b.amount());
}
