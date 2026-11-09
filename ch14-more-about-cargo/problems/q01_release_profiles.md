<!-- 문제 q01 — 유형: 출력 예측 | 난이도: ★☆☆ | 관련 절: 14.1 릴리즈 프로필을 통한 빌드 커스터마이징하기 -->
<!-- 실행: 아래 파일 구조를 `cargo new`로 직접 만들어 `cargo build`, `cargo build --release`로 확인 -->

# 문제 q01 — 릴리즈 프로필

- 유형: 출력 예측 | 난이도: ★☆☆ | 관련 절: 14.1 릴리즈 프로필을 통한 빌드 커스터마이징하기

## 상황

패키지 `profile_demo`의 `Cargo.toml`이 다음과 같다.

```toml
[package]
name = "profile_demo"
version = "0.1.0"
edition = "2021"

[dependencies]

[profile.dev]
opt-level = 2
```

## 질문

1. `cargo build`를 실행하면 어떤 프로필로, 어떤 `opt-level`로 빌드되는가? 실행 파일은 `target/` 아래 어느 폴더에 생기는가?
2. `cargo build --release`는 어떤 `opt-level`로 빌드되는가? 실행 파일은 어느 폴더에 생기는가?
3. `cargo run`은 둘 중 어느 프로필을 쓰는가?
4. 위 `Cargo.toml`에 `[profile.release]`와 `opt-level = 0`을 추가하면 `cargo build --release`의 결과물은 어떻게 달라지는가? 폴더 이름도 바뀌는가?
5. 이 패키지를 작업공간의 member로 옮기고, 위 `[profile.dev]` 설정을 member의 `Cargo.toml`에 그대로 둔다면 설정이 적용되는가?
