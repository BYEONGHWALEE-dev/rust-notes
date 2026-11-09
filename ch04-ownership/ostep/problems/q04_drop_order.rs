// 문제 q04 — 유형: 출력 예측 | 난이도: ★★★ | OSTEP 14.3 The free() Call / 14.4 Forgetting To Free
// 질문: 출력 전체를 순서대로 예측하라. "free ..."는 몇 번, 어떤 순서로 찍히나? 한 번도 안 찍히는(leak) 값이 있나?
// 뒤 장 미리 보기: 튜플 구조체(5장), Drop 트레이트(15장). "값이 버려질 때 drop()이 자동 호출된다"만 알면 된다.
// 확인: rustc --edition 2021 q04_drop_order.rs && ./q04_drop_order   (unused variable 경고가 나와도 무시)
struct Mem(&'static str);

impl Drop for Mem {
    fn drop(&mut self) {
        println!("free {}", self.0);
    }
}

fn take(m: Mem) {
    println!("take {}", m.0);
}

fn give() -> Mem {
    let tmp = Mem("tmp");
    let out = Mem("out");
    println!("give");
    out
}

fn main() {
    let a = Mem("a");
    let b = Mem("b");
    take(a);
    let c = give();
    {
        let d = Mem("d");
        println!("inner {}", d.0);
    }
    let b = Mem("b2");
    println!("end {} {}", b.0, c.0);
}
