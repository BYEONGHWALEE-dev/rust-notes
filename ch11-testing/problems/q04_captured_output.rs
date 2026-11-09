// 문제 q04 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 11.2 테스트 실행 방법 제어하기
// 실행: rustc --edition 2021 --test q04_captured_output.rs && ./q04_captured_output
//       그다음 ./q04_captured_output --show-output
// 질문: 두 실행 각각에서 "A: ...", "B: ...", "C: ..." 세 줄 중 어떤 줄이 터미널에 보이는가?
//       보인다면 출력의 어느 구역(성공 쪽인지 실패 쪽인지)에 나타나는지도 적어라.
//       (각 테스트가 출력되는 순서는 묻지 않는다.)

fn double(x: i32) -> i32 {
    x * 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passes() {
        let v = double(2);
        println!("A: passes got {}", v);
        assert_eq!(4, v);
    }

    #[test]
    fn fails() {
        let v = double(3);
        println!("B: fails got {}", v);
        assert_eq!(5, v);
        println!("C: after the assertion");
    }
}
