// 문제 q01 — 유형: 출력 예측 | 난이도: ★★☆ | 관련 절: 11.1 테스트 작성 방법
// 실행: rustc --edition 2021 --test q01_should_panic_and_result.rs && ./q01_should_panic_and_result
// 질문: 다섯 테스트 각각이 ok인지 FAILED인지 맞히고, 마지막 `test result:` 줄의
//       passed / failed 개수를 적어 보라. FAILED라면 libtest가 어떤 이유로 실패라고 보는지도 적어라.

pub struct Guess {
    value: i32,
}

impl Guess {
    pub fn new(value: i32) -> Guess {
        if value < 1 {
            panic!("Guess value must be greater than or equal to 1, got {}.", value);
        } else if value > 100 {
            panic!("Guess value must be less than or equal to 100, got {}.", value);
        }

        Guess { value }
    }

    pub fn value(&self) -> i32 {
        self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "less than or equal to 100")]
    fn a_greater_than_100() {
        Guess::new(200);
    }

    #[test]
    #[should_panic(expected = "less than or equal to 100")]
    fn b_less_than_1() {
        Guess::new(0);
    }

    #[test]
    #[should_panic]
    fn c_in_range() {
        Guess::new(50);
    }

    #[test]
    fn d_result_ok() -> Result<(), String> {
        if Guess::new(7).value() == 7 {
            Ok(())
        } else {
            Err(String::from("value is not 7"))
        }
    }

    #[test]
    fn e_result_err() -> Result<(), String> {
        let g = Guess::new(100);
        if g.value() % 2 == 1 {
            Ok(())
        } else {
            Err(format!("{} is even", g.value()))
        }
    }
}
