# rust-notes

『The Rust Programming Language』 한국어판([doc.rust-kr.org](https://doc.rust-kr.org), Rust 1.67.1 기준)을 장별로 공부하는 레포.

- 교재 PDF: `~/Desktop/LEE/GoogleDrive/Ebook/Rust/The Rust Programming Language.pdf`
- 예제 코드 출처: [rust-kr/doc.rust-kr.org](https://github.com/rust-kr/doc.rust-kr.org)의 `listings/` (MIT/Apache-2.0). PDF와 같은 한국어 주석 코드다.

## 장 디렉토리 구성

```
chNN-<주제>/
├── README.md     # 절 목차(원문 링크), 예제 목록, 3줄 요약 칸
├── examples/     # 책 예제. 폴더 하나가 cargo 패키지 하나. output.txt = 책에 실린 실제 출력
├── exercises/    # 책 본문이 직접 해 보라고 낸 과제 (빈 뼈대)
├── problems/     # 연습 문제 (컴파일될까? / 고쳐 보세요 / 출력 예측 / C 대응)
├── answers/      # 문제·과제 정답과 해설. 문제를 푼 뒤에 연다
└── notes/        # 내 정리 노트
```

## 공부 순서 (세션 하나)

1. PDF로 절을 읽는다.
2. 예제를 보지 않고 직접 타이핑한다. 막히면 `examples/`와 비교한다.
   ```bash
   cd ch04-ownership/examples/listing-04-01 && cargo run
   ```
3. 문제를 푼다. 정답 예측을 먼저 적고 컴파일러로 확인한다.
   ```bash
   cd ch04-ownership/problems && rustc --edition 2021 q01_*.rs && ./q01_*
   ```
   `rustc`는 edition을 안 주면 2015로 컴파일해서 에러 문구가 책과 달라질 수 있다.
4. `answers/qNN.md`로 채점하고 "내 풀이 기록"을 채운다. 틀린 이유가 가장 남는 기록이다.
5. 장 `README.md`의 3줄 요약을 채우고, 같은 개념으로 문제를 하나 직접 만들어 `problems/`에 추가한다.

> `answers/`의 예상 에러 메시지는 Rust가 설치되지 않은 상태에서 작성했다(`검증: 미실행`). 직접 컴파일해 보고 다르면 고쳐 두자. 그 차이가 공부거리다.

## 진행 체크리스트

| 장 | 주제 | 읽기 | 예제 | 과제 | 문제 | 요약 |
|---|---|---|---|---|---|---|
| [01](ch01-getting-started) | 시작해봅시다 | [ ] | [ ] | [ ] | [ ] | [ ] |
| [02](ch02-guessing-game) | 추리 게임 | [ ] | [ ] | [ ] | [ ] | [ ] |
| [03](ch03-common-concepts) | 일반적인 프로그래밍 개념 | [ ] | [ ] | [ ] | [ ] | [ ] |
| [04](ch04-ownership) | 소유권 이해하기 | [ ] | [ ] | [ ] | [ ] | [ ] |
| [05](ch05-structs) | 구조체 | [ ] | [ ] | [ ] | [ ] | [ ] |
| [06](ch06-enums-and-match) | 열거형과 패턴 매칭 | [ ] | [ ] | [ ] | [ ] | [ ] |
| [07](ch07-packages-and-modules) | 패키지, 크레이트, 모듈 | [ ] | [ ] | [ ] | [ ] | [ ] |
| [08](ch08-collections) | 일반적인 컬렉션 | [ ] | [ ] | [ ] | [ ] | [ ] |
| [09](ch09-error-handling) | 에러 처리 | [ ] | [ ] | [ ] | [ ] | [ ] |
| [10](ch10-generics-traits-lifetimes) | 제네릭, 트레이트, 라이프타임 | [ ] | [ ] | [ ] | [ ] | [ ] |
| [11](ch11-testing) | 자동화 테스트 | [ ] | [ ] | [ ] | [ ] | [ ] |
| [12](ch12-io-project) | I/O 프로젝트 (minigrep) | [ ] | [ ] | [ ] | [ ] | [ ] |
| [13](ch13-closures-and-iterators) | 클로저와 반복자 | [ ] | [ ] | [ ] | [ ] | [ ] |
| [14](ch14-more-about-cargo) | 카고와 crates.io | [ ] | [ ] | [ ] | [ ] | [ ] |
| [15](ch15-smart-pointers) | 스마트 포인터 | [ ] | [ ] | [ ] | [ ] | [ ] |
| [16](ch16-concurrency) | 겁 없는 동시성 | [ ] | [ ] | [ ] | [ ] | [ ] |
| [17](ch17-oop) | 객체 지향 기능 | [ ] | [ ] | [ ] | [ ] | [ ] |
| [18](ch18-patterns) | 패턴과 매칭 | [ ] | [ ] | [ ] | [ ] | [ ] |
| [19](ch19-advanced-features) | 고급 기능 | [ ] | [ ] | [ ] | [ ] | [ ] |
| [20](ch20-web-server) | 멀티스레드 웹 서버 | [ ] | [ ] | [ ] | [ ] | [ ] |

## OSTEP 연결

xv6를 Rust로 포팅하기 위한 준비로 『Operating Systems: Three Easy Pieces』를 Rust 장 사이에 섞는다. 관련 장 안의 `ostep/`에 README(읽기 포인트·세션 진행안), 예제(Rust + C), 문제·정답, Homework 안내가 있다.

- 교재 PDF: `~/Desktop/LEE/GoogleDrive/Ebook/Operating System/Operating Systems - Three Easy Pieces.pdf`
- C 예제는 clang(macOS)으로 실제 실행해 확인했다. Rust 코드는 미실행이다.
- Homework 시뮬레이터: `git clone https://github.com/remzi-arpacidusseau/ostep-homework`

| 로드맵 | Rust 장 | OSTEP 장 | 진행 |
|---|---|---|---|
| 1단계 | [04 소유권](ch04-ownership/ostep) | 14 Memory API (2단계 내용, 소유권과 직결) | [ ] |
| 1단계 | [05 구조체](ch05-structs/ostep) | 4 프로세스 (4.1~4.3) | [ ] |
| 1단계 | [06 열거형](ch06-enums-and-match/ostep) | 4 프로세스 상태 (4.4~4.5) | [ ] |
| 1단계 | [07 모듈](ch07-packages-and-modules/ostep) | 6 Limited Direct Execution | [ ] |
| 1단계 | [08 컬렉션](ch08-collections/ostep) | 7 스케줄링 | [ ] |
| 1단계 | [09 에러 처리](ch09-error-handling/ostep) | 5 Process API | [ ] |
| 1단계 | [10 제네릭·트레이트](ch10-generics-traits-lifetimes/ostep) | 7 이어서 + 8 MLFQ(선택) | [ ] |
| 영속성 미리 보기 | [12 I/O 프로젝트](ch12-io-project/ostep) | 39 Files and Directories | [ ] |
| 2단계 | [15 스마트 포인터](ch15-smart-pointers/ostep) | 13 주소 공간, 17 Free-Space | [ ] |
| 3단계 | [16 동시성](ch16-concurrency/ostep) | 26~32 (spinlock 직접 만들기 포함) | [ ] |
| 2단계 | [18 패턴](ch18-patterns/ostep) | 16 Segmentation | [ ] |
| 2단계 | [19 고급 기능](ch19-advanced-features/ostep) | 15, 18~20 주소 변환·페이징·TLB (bump allocator 직접 만들기) | [ ] |

책 순서상 ch16(동시성)이 ch18·19보다 앞이지만, 로드맵 순서(2단계 → 3단계)대로 하려면 ch15 → ch18 → ch19 → ch16 순으로 OSTEP 부분을 진행한다.

부록(키워드, 연산자, 파생 가능한 트레이트 등)은 코드 예제가 없어 디렉토리를 두지 않았다. 필요할 때 PDF로 본다.

## 같이 보면 좋은 것

- [rustlings](https://github.com/rust-lang/rustlings): 책 순서에 맞춘 연습 문제. `cargo install rustlings`
- [Rust by Example 한국어판](https://doc.rust-kr.org/rust-by-example-ko/)
- [Brown 대학 인터랙티브판](https://rust-book.cs.brown.edu): 장마다 퀴즈가 있다.
