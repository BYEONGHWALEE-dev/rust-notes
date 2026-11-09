<!-- 문제 q05 — 유형: 출력 예측 | 난이도: ★★☆ | OSTEP 7.7 Round Robin (그림 7.6·7.7) / Rust 10.1 제네릭 -->
# q05. simulate 출력 예측

`examples/scheduler-trait/src/main.rs`의 `main`을 아래로 바꿨다. 출력 9줄을 예측하라.

```rust
fn main() {
    let w = make_workload(&[("A", 0, 5), ("B", 0, 5), ("C", 0, 5)]);
    println!("{}", simulate(&mut Sjf, &w));
    println!("{}", simulate(&mut RoundRobin { quantum: 1 }, &w));
    println!("{}", simulate(&mut RoundRobin { quantum: 5 }, &w));
}
```

생각할 것:
1. 길이가 모두 같을 때 `shortest`는 누구를 고르나?
2. RR(q=1)의 timeline 구간(segment)은 몇 개인가? (`Display`는 8개를 넘으면 개수만 찍는다)
3. RR(q=5)는 어떤 정책과 똑같이 동작하나? 왜?
4. 이 세 호출로 `simulate`는 몇 개의 서로 다른 함수로 컴파일되나? (단형화, monomorphization)
