// 문제 q02 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 3.1 변수와 가변성 > 섀도잉
// 질문: 컴파일해 실행하면 무엇이 출력될까? (A~D 각 줄)
// 7, seven, sev
fn main() {
    let x = 2;
    let x = x * 3;

    // 블록 안에서 만든 x는 이 블록 안에서만 유효함. 블록이 닫히면 사라지고, 가려져 있던 바깥 x2가 다시 보임.
    {
        let x = x + 1;
        println!("A: {x}");
        let x = "seven";
        println!("B: {x}");
    }

    println!("C: {x}");

    let x = x > 5;
    println!("D: {x}");
}
