# 10장 책 과제

| 번호 | 과제 | 관련 절 | 폴더 | 모범 답안 |
|---|---|---|---|---|
| 01 | `longest` 함수로 라이프타임 실험하기 | 10.3 라이프타임으로 참조자의 유효성 검증하기 (함수 시그니처에서 라이프타임 명시하기) | [01_longest_lifetime_experiments](01_longest_lifetime_experiments) | [answers/exercises_01.md](../answers/exercises_01.md) |

실행: `cd exercises/01_longest_lifetime_experiments && cargo build` (실패 예상 실험은 하나씩 주석을 풀어 확인)

## 01. `longest` 함수로 라이프타임 실험하기

원문(10.3절, 예제 10-23 설명 뒤):

> `longest` 함수에 다양한 값, 다양한 라이프타임의 참조자를 넘겨보고,
> 반환한 참조자를 여러 방식으로 사용해 보세요. 컴파일하기 전에
> 코드가 대여 검사기를 통과할 수 있을지 혹은 없을지 예상해 보고,
> 여러분의 생각이 맞았는지 확인해 보세요!

10.1절(제네릭), 10.2절(트레이트)에는 독자에게 직접 해 보라고 제시한 과제가 없다.
