# 책 과제 02 모범 답안 — 피그 라틴 변환

> 검증: 미실행 (Rust 미설치 상태에서 작성. `cd exercises/02_pig_latin && cargo run`으로 확인할 것)

## 코드

```rust
fn is_vowel(c: char) -> bool {
    "aeiouAEIOU".contains(c)
}

fn pig_latin_word(word: &str) -> String {
    // 바이트 인덱스(&word[0..1])로 자르면 멀티바이트 문자에서 panic하므로 char 단위로 꺼낸다.
    let mut chars = word.chars();
    let first = match chars.next() {
        Some(c) => c,
        None => return String::new(),
    };

    if is_vowel(first) {
        format!("{}-hay", word)
    } else {
        // chars.as_str()은 첫 char를 소비한 뒤 남은 부분을 &str로 돌려준다.
        format!("{}-{}ay", chars.as_str(), first)
    }
}

fn pig_latin(text: &str) -> String {
    let mut result = String::new();
    for word in text.split_whitespace() {
        if !result.is_empty() {
            result.push(' ');
        }
        result.push_str(&pig_latin_word(word));
    }
    result
}

fn main() {
    for text in ["first apple", "Hello World", "안녕 rust", "a"] {
        println!("{} -> {}", text, pig_latin(text));
    }
}
```

## 예상 출력

```
first apple -> irst-fay apple-hay
Hello World -> ello-Hay orld-Way
안녕 rust -> 녕-안ay ust-ray
a -> a-hay
```

## 포인트: "UTF-8 인코딩에 대한 세부 사항을 명심하세요"

- 흔한 오답:
  ```rust
  let first = &word[0..1];
  let rest = &word[1..];
  ```
  ASCII에서는 동작한다. 하지만 `"안녕"`은 '안'이 3바이트라 `&word[0..1]`이 문자 경계가 아니다. 그래서 런타임 panic `byte index 1 is not a char boundary`가 난다(8.2절 "문자열 슬라이싱하기").
- `chars()`로 첫 `char`를 꺼내면 바이트 수를 몰라도 된다. 남은 부분은 `Chars::as_str()`로 얻거나, `&word[first.len_utf8()..]`로 자를 수도 있다(`len_utf8`은 그 char의 바이트 수).
- 한계: 책 규칙대로 *첫 자음 하나*만 옮긴다. 영어 피그 라틴의 자음군 규칙(`string` → `ing-stray`)이나 구두점(`hello,`)은 처리하지 않는다. 확장해 볼 만하다.

## 내 풀이 기록
- 내 예측:
- 실제 결과:
- 왜 달랐나:
