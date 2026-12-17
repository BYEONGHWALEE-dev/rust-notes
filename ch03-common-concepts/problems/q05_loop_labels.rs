// 문제 q05 — 유형: 출력 예측 | 난이도: ★★★ | 관련 절: 3.5 제어 흐름 > 루프 라벨로 여러 반복문 사이에 모호함 없애기
// 질문: 컴파일해 실행하면 무엇이 몇 줄 출력될까?
// 'outer: 는 로프 레이블 문법임. 이 레이블을 사용하면 반복문의 깊이에 상관없이 해당 반복문 깊이를 탈출 가능함.
// break 가 갈리면 해당 loop 를 탈출함.
// 2-depth 에서 걸리면 count+=1 로 가버림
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
