// 문제 q05 — 유형: 출력 예측 | 난이도: ★★★ | 관련 절: 3.5 제어 흐름 > 루프 라벨로 여러 반복문 사이에 모호함 없애기
// 질문: 컴파일해 실행하면 무엇이 몇 줄 출력될까?
fn main() {
    let mut count = 0;

    'outer: loop {
        let mut remaining = 3;

        loop {
            if remaining == 1 {
                break;
            }
            if count == 2 {
                break 'outer;
            }
            println!("{count}-{remaining}");
            remaining -= 1;
        }

        count += 1;
    }

    println!("end {count}");
}
