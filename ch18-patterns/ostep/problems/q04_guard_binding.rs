// 문제 q04 — 유형: 출력 예측 | 난이도: ★★☆ | OSTEP 16.1~16.3 (그림 16.1 주소 공간) / Rust 18.3 범위 매칭, 매치 가드, @ 바인딩
// 질문: 출력 9줄을 예측하라. 특히 0x0800, 0x1069, 0x37FF, 0x4000 이 어느 갈래로 가는지 이유와 함께.
// 확인: rustc --edition 2021 q04_guard_binding.rs && ./q04_guard_binding

fn classify(va: u32) -> String {
    match va {
        0 => String::from("null page"),
        v @ 1..=0x07FF => format!("code +{}", v),
        v @ 0x1000..=0x17FF if v % 4 == 0 => format!("heap aligned +{}", v - 0x1000),
        v @ 0x1000..=0x17FF => format!("heap +{}", v - 0x1000),
        v @ 0x3800..=0x3FFF => format!("stack -{}", 0x4000 - v),
        v if v > 0x3FFF => format!("not a 14-bit address: {:#x}", v),
        _ => String::from("hole (segfault)"),
    }
}

fn main() {
    for va in [0, 100, 0x0800, 0x1068, 0x1069, 0x3C00, 0x3800, 0x37FF, 0x4000] {
        println!("{:#06x}: {}", va, classify(va));
    }
}
