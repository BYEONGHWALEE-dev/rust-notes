# 책 과제 01 모범 답안 — longest 함수로 라이프타임 실험하기

> 검증: 미실행 (Rust 미설치 상태에서 작성. `cd exercises/01_longest_lifetime_experiments && cargo build`로 실험마다 확인할 것)

기준 함수:

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

핵심 규칙: 반환값의 라이프타임 `'a`는 `x`와 `y`가 *둘 다* 유효한 구간, 즉 둘 중 짧은 쪽이다. 컴파일러는 실제로 어느 쪽이 반환되는지(길이 비교 결과) 보지 않는다.

## 실험과 예상 결과

### 실험 1. 같은 스코프 — 통과

```rust
let a = String::from("abcd");
let b = String::from("xyz");
let r = longest(a.as_str(), b.as_str());
println!("{}", r);
```

`a`, `b`가 `r`의 마지막 사용보다 오래 산다.

### 실험 2. 짧은 쪽이 안쪽 스코프, 결과도 안쪽에서만 사용 (예제 10-22) — 통과

```rust
let a = String::from("long string is long");
{
    let b = String::from("xyz");
    let r = longest(a.as_str(), b.as_str());
    println!("{}", r);
}
```

### 실험 3. 결과를 바깥에서 사용 (예제 10-23) — 실패

```rust
let a = String::from("long string is long");
let r;
{
    let b = String::from("xyz");
    r = longest(a.as_str(), b.as_str());
}
println!("{}", r);
```

`error[E0597]: `b` does not live long enough`. 실제로는 `a`가 더 길어서 `a`가 반환되지만 컴파일러는 시그니처만 보고 판단한다.

### 실험 4. 짧은 쪽을 문자열 리터럴로 — 통과

```rust
let a = String::from("long string is long");
let r;
{
    let b = "xyz"; // &'static str
    r = longest(a.as_str(), b);
}
println!("{}", r);
```

`b` 변수는 스코프를 벗어나지만, 가리키는 데이터는 프로그램 바이너리에 있어 `'static`이다. 이제 `'a`는 `a`의 대여 구간으로 정해지고 `r`의 사용이 그 안에 있다.

### 실험 5. 바깥 변수에 대입하되 스코프 뒤에서 쓰지 않음 — 통과

```rust
let a = String::from("abc");
let r;
{
    let b = String::from("xyz");
    r = longest(a.as_str(), b.as_str());
    println!("{}", r);
}
```

NLL: 대여는 *마지막 사용*까지만 유효하다. `r`을 스코프 밖에서 쓰지 않으면 문제가 없다.

### 실험 6. 반환값으로 새 String을 만들어 바깥으로 — 통과

```rust
let a = String::from("abc");
let owned;
{
    let b = String::from("xyzw");
    owned = longest(a.as_str(), b.as_str()).to_string();
}
println!("{}", owned);
```

`to_string()`으로 소유한 `String`을 만들었으므로 더는 `b`를 빌리지 않는다.

### 실험 7. `longest`가 항상 `x`만 반환하고 `y`의 `'a`를 지움 — 통과

```rust
fn longest_x<'a>(x: &'a str, y: &str) -> &'a str {
    println!("{}", y);
    x
}
```

실험 3의 코드를 `longest_x`로 바꾸면 통과한다. 반환값이 `y`와 무관하다고 시그니처가 말하기 때문이다(10.3절 "라이프타임의 측면에서 생각하기").

### 실험 8. 반대로 `y`만 반환하면서 `y`에 `'a`가 없음 — 실패

```rust
fn longest_bad<'a>(x: &'a str, y: &str) -> &'a str {
    y
}
```

함수 정의 자체가 컴파일되지 않는다. `y`의 라이프타임이 `'a`보다 길다는 보장이 없기 때문이다. 예상 메시지는 `error[E0621]: explicit lifetime required in the type of `y``다("`y`의 타입에 `'a`를 붙이라"는 뜻). 버전에 따라 `lifetime may not live long enough`로 나올 수도 있다.

## 정리 표

| 실험 | 예측 | 이유 |
|---|---|---|
| 1 같은 스코프 | 통과 | 두 원본 모두 결과 사용보다 오래 삶 |
| 2 안쪽에서만 사용 | 통과 | 결과 사용이 짧은 쪽 구간 안 |
| 3 바깥에서 사용 | 실패 E0597 | `'a` = 짧은 쪽, 사용이 구간 밖 |
| 4 리터럴 | 통과 | 리터럴은 `'static` |
| 5 바깥 변수, 안에서만 사용 | 통과 | NLL: 마지막 사용까지만 대여 |
| 6 `to_string()` | 통과 | 소유권 있는 값으로 복사 |
| 7 `y`에 `'a` 없음, `x` 반환 | 통과 | 반환이 `y`와 무관 |
| 8 `y`에 `'a` 없음, `y` 반환 | 실패 | 함수 본문이 시그니처의 약속을 어김 |

## 내 풀이 기록
- 내 예측:
- 실제 결과:
- 왜 달랐나:
