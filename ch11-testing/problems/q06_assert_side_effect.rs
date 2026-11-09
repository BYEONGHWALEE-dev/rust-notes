// 문제 q06 — 유형: C 대응 | 난이도: ★★★ | 관련 절: 11.1 테스트 작성 방법 / 11.3 테스트 조직화
// 실행: rustc --edition 2021 q06_assert_side_effect.rs && ./q06_assert_side_effect
//       rustc --edition 2021 --test q06_assert_side_effect.rs -o q06_test && ./q06_test
// 질문:
//   (1) 첫 번째 실행(일반 빌드)의 출력은?
//   (2) 두 번째 실행(테스트 빌드)에서 `main`은 실행되는가? 테스트는 몇 개 돌고 결과는?
//   (3) 아래 C 코드는 이 프로그램을 그대로 옮긴 것이다. `cc -DNDEBUG prog.c`(릴리스 빌드에서 흔한 설정)로
//       빌드하면 출력이 어떻게 바뀌는가? Rust의 `assert!`와 `#[cfg(test)]`는 각각 무엇이 다른가?
//
//   #include <assert.h>
//   #include <stdio.h>
//
//   static int stack[3] = {1, 2, 3};
//   static int len = 3;
//
//   static int pop(int *out) {
//       if (len == 0) return 0;
//       *out = stack[--len];
//       return 1;
//   }
//
//   int main(void) {
//       int top;
//       assert(pop(&top));
//       printf("len = %d\n", len);
//       return 0;
//   }

fn pop(v: &mut Vec<i32>) -> Option<i32> {
    v.pop()
}

fn main() {
    let mut stack = vec![1, 2, 3];
    assert!(pop(&mut stack).is_some());
    println!("len = {}", stack.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pop_until_empty() {
        let mut stack = vec![1, 2, 3];
        assert_eq!(pop(&mut stack), Some(3));
        assert_eq!(pop(&mut stack), Some(2));
        assert_eq!(pop(&mut stack), Some(1));
        assert_eq!(pop(&mut stack), None);
    }
}
