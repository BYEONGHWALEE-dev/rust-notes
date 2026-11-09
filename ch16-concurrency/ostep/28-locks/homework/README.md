# OSTEP 28장 Homework (Simulation) — x86.py로 락 코드 돌려 보기

26장과 같은 `x86.py`를 쓴다. 아래는 질문 요지다(원문 그대로가 아님).

## 준비

```sh
git clone https://github.com/remzi-arpacidusseau/ostep-homework
cd ostep-homework/threads-locks   # 폴더 이름은 레포에서 확인
cat flag.s test-and-set.s peterson.s
ls *.s                            # ticket.s, test-and-test-and-set.s, yield.s 등이 더 있을 수 있다(레포에서 확인)
```

## 질문 요지

1. `flag.s`: 메모리 변수 하나로 "락"을 흉내 낸 코드. 무엇을 하려는지 이해하라.
2. 기본값으로 돌리면 제대로 동작하나? `-M`, `-R`로 변수·레지스터를 추적하고 `-c`로 확인. `flag`에 마지막으로 남는 값은?
3. `-a bx=2,bx=2`처럼 `%bx`(반복 횟수)를 바꾸면? 2번 답이 어떻게 바뀌나?
4. bx를 크게 하고 `-i`로 interrupt 빈도를 바꿔 가며: 어떤 값이 나쁜 결과, 어떤 값이 좋은 결과를 내나?
5. `test-and-set.s`: `xchg`로 만든 락. acquire와 release는 각각 어떻게 쓰였나?
6. `-i`를 바꾸며 여러 번 반복: 항상 정확한가? CPU를 비효율적으로 쓰는 경우가 있나? 그 낭비를 어떻게 수치로 잴까?
7. `-P`로 스케줄을 직접 지정해 "스레드 0이 락을 잡은 상태에서 스레드 1이 잡으려는" 경우를 만들어라. 올바르게 동작하나? 그 밖에 무엇을 시험해야 하나?
8. `peterson.s`: Peterson 알고리즘(본문 28.6 옆 글상자, 원자 명령 없이 load/store만으로 두 스레드 상호 배제). 코드를 이해하라.
9. `-i`를 바꿔 가며 돌려 보라. 어떤 다양한 행동이 보이나?
10. `-P`로 스케줄을 제어해 이 코드가 정확함을 "증명"할 수 있나? 보여야 할 경우들은? (mutual exclusion과 deadlock 회피 관점)

## Rust 확장 과제

- **Peterson 알고리즘을 Rust로**: `flag: [AtomicBool; 2]`, `turn: AtomicUsize`로 두 스레드 락을 만들어 카운터를 보호해 보라. 모든 연산을 `Ordering::SeqCst`로 하면 동작하고, `Relaxed`/`Acquire`/`Release`만 쓰면 현대 CPU의 store→load 재배치 때문에 깨질 수 있다. 왜 OSTEP이 "현대 하드웨어에서는 Peterson이 그대로는 동작하지 않는다"고 하는지 Ordering으로 설명해 보라.
- **x86.py 미니 버전**(26장 확장 과제)에 `Xchg(addr)` 명령을 추가해 `flag.s`와 `test-and-set.s`를 비교해 보라.
