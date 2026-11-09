# 책 과제 01 모범 답안 — 중간값과 최빈값

> 검증: 미실행 (Rust 미설치 상태에서 작성. `cd exercises/01_median_mode && cargo run`으로 확인할 것)

## 설계 결정

| 상황 | 결정 | 이유 |
|---|---|---|
| 빈 리스트 | `None` 반환 | 값이 없을 수 있음을 타입으로 드러낸다(6장 `Option`). panic보다 호출자가 다루기 쉽다. |
| 짝수 개 | 가운데 두 값의 평균(`f64`) | 통계에서 일반적인 정의. 그래서 중간값 반환 타입은 `Option<f64>`. |
| 최빈값 동률 | 가장 작은 값 | `HashMap` 순회 순서는 실행마다 다를 수 있다. 규칙을 정하지 않으면 결과가 실행마다 달라진다. |

## 코드

```rust
use std::collections::HashMap;

fn median(numbers: &[i32]) -> Option<f64> {
    if numbers.is_empty() {
        return None;
    }
    // 원본 순서를 바꾸지 않으려고 복사본을 정렬한다.
    let mut sorted = numbers.to_vec();
    sorted.sort();
    let mid = sorted.len() / 2;
    if sorted.len() % 2 == 0 {
        Some((sorted[mid - 1] as f64 + sorted[mid] as f64) / 2.0)
    } else {
        Some(sorted[mid] as f64)
    }
}

fn mode(numbers: &[i32]) -> Option<i32> {
    let mut counts = HashMap::new();
    for n in numbers {
        let count = counts.entry(*n).or_insert(0);
        *count += 1;
    }

    let mut best: Option<(i32, u32)> = None;
    for (value, count) in &counts {
        best = match best {
            None => Some((*value, *count)),
            Some((best_value, best_count)) => {
                // 동률이면 작은 값을 고른다. HashMap 순회 순서에 결과가 좌우되지 않게 하기 위해서다.
                if *count > best_count || (*count == best_count && *value < best_value) {
                    Some((*value, *count))
                } else {
                    Some((best_value, best_count))
                }
            }
        };
    }

    match best {
        Some((value, _)) => Some(value),
        None => None,
    }
}

fn main() {
    let lists = [
        vec![3, 1, 4, 1, 5, 9, 2, 6, 5, 3, 5],
        vec![4, 1, 3, 2],
        vec![7, 7, 2, 2],
        vec![],
    ];
    for list in &lists {
        println!("{:?} -> median {:?}, mode {:?}", list, median(list), mode(list));
    }
}
```

## 예상 출력

```
[3, 1, 4, 1, 5, 9, 2, 6, 5, 3, 5] -> median Some(4.0), mode Some(5)
[4, 1, 3, 2] -> median Some(2.5), mode Some(1)
[7, 7, 2, 2] -> median Some(4.5), mode Some(2)
[] -> median None, mode None
```

## 포인트

- 함수 인자를 `&Vec<i32>`가 아니라 `&[i32]`(슬라이스)로 받는다. `&Vec<i32>`도 deref coercion으로 넘길 수 있고 배열 슬라이스도 받을 수 있어 더 범용적이다(4.3절 문자열 슬라이스와 같은 이유).
- `sort()`는 제자리 정렬이라 `numbers`(불변 슬라이스)에는 쓸 수 없다. 그래서 `to_vec()`으로 복사한다.
- `counts.entry(*n).or_insert(0)`는 8.3절 예제 8-25(단어 세기)와 같은 패턴이다.
- 마지막 `match best`는 13장에서 배울 `best.map(|(v, _)| v)`로 줄일 수 있다.

## 내 풀이 기록
- 내 예측:
- 실제 결과:
- 왜 달랐나:
