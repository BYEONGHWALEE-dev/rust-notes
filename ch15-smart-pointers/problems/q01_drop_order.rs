// 문제 q01 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 15.3 Drop 트레이트로 메모리 정리 코드 실행하기
// 실행: rustc --edition 2021 q01_drop_order.rs && ./q01_drop_order
// 질문: 이 프로그램의 출력을 순서대로 적어 보라. (컴파일 경고는 무시한다.)

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Pair {
    first: Noisy,
    second: Noisy,
}

fn main() {
    let a = Noisy("a");
    let p = Pair {
        first: Noisy("p.first"),
        second: Noisy("p.second"),
    };
    {
        let inner = Noisy("inner");
        println!("inner block ends");
    }
    let s = Noisy("s1");
    let s = Noisy("s2");
    drop(a);
    println!("main ends");
}
