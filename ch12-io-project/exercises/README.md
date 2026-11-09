# 12장 책 과제

| 번호 | 폴더 | 과제 | 관련 절 |
|---|---|---|---|
| 01 | [01_ignore_case_arg_or_env](01_ignore_case_arg_or_env) | 대소문자 구분 옵션을 커맨드 라인 인수와 환경 변수 둘 다로 제어하고 우선순위 정하기 | 12.5 환경 변수 사용하기 |

모범 답안: `../answers/exercises_01.md`

## 01. 대소문자 구분 옵션을 인수와 환경 변수로 제어하기

원문(12.5 환경 변수 사용하기, 절 끝):

> 어떤 프로그램들은 같은 환경값에 대해 인수와 환경 변수 *모두를* 사용할 수
> 있게 합니다. 그러한 경우에는 보통 한쪽이 다른 쪽에 대해 우선순위를 갖도록
> 결정합니다. 연습용으로 대소문자 구분 옵션을 커맨드 라인 혹은
> 환경 변수로 제어하는 시도를 직접 해보세요. 한쪽은 대소문자를
> 구분하도록 하고 다른 쪽은 대소문자 구분을 무시하도록 설정되어 실행되었을
> 경우에는 커맨드 라인 인수 쪽 혹은 환경 변수 쪽이 우선권을 갖도록 하는
> 결정이 필요합니다.

출발점: 예제 12-24 (`examples/listing-12-24`)의 `lib.rs`, `main.rs`, `poem.txt`. 지금은 `IGNORE_CASE` 환경 변수만 본다.

할 일:
1. 커맨드 라인 인수(예: `--ignore-case`, `--case-sensitive`)로도 대소문자 구분 여부를 정할 수 있게 한다.
2. 인수와 환경 변수가 반대로 설정됐을 때 어느 쪽이 이기는지 정하고 구현한다.
3. 우선순위 규칙을 테스트로 검증한다.

실행:

```sh
cd exercises/01_ignore_case_arg_or_env && cargo run -- to poem.txt
cd exercises/01_ignore_case_arg_or_env && IGNORE_CASE=1 cargo run -- to poem.txt
cd exercises/01_ignore_case_arg_or_env && cargo run -- to poem.txt --ignore-case
cd exercises/01_ignore_case_arg_or_env && IGNORE_CASE=1 cargo run -- to poem.txt --case-sensitive
cd exercises/01_ignore_case_arg_or_env && cargo test
```
