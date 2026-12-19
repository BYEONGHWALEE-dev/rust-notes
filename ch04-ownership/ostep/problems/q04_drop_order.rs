// 문제 q04 — 유형: 출력 예측 | 난이도: ★★★ | OSTEP 14.3 The free() Call / 14.4 Forgetting To Free
// 질문: 출력 전체를 순서대로 예측하라. "free ..."는 몇 번, 어떤 순서로 찍히나? 한 번도 안 찍히는(leak) 값이 있나?
// 뒤 장 미리 보기: 튜플 구조체(5장), Drop 트레이트(15장). "값이 버려질 때 drop()이 자동 호출된다"만 알면 된다.
// 확인: rustc --edition 2021 q04_drop_order.rs && ./q04_drop_order   (unused variable 경고가 나와도 무시)
struct Mem(&'static str); // static 은 lifetime 표시로 .rodata에 박혀있음. 그래서 프로그램이 시작해서 끝날 때까지 유요함.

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
    take(a); // a의 소유권이 넘어가고 스코프까 끝나서 없어짐. take
    let c = give(); // c 가 out 을 물려받음. give
    {
        let d = Mem("d");
        println!("inner {}", d.0); // inner 
    }
    let b = Mem("b2"); // b2 로 다시 사용됨.
    println!("end {} {}", b.0, c.0); // b2 out
}

take a
free a 
give
free tmp
inner d
free d
end b2 out
free b2
free out
free b