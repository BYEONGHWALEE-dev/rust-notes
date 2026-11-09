# OSTEP 26장 Homework (Simulation) — x86.py

원문 Homework는 `x86.py`로 작은 어셈블리 프로그램을 여러 스레드로 돌리면서 interleaving을 관찰한다. 아래는 질문 요지다(원문 그대로가 아님).

## 준비

```sh
git clone https://github.com/remzi-arpacidusseau/ostep-homework
cd ostep-homework/threads-intro   # 폴더 이름은 레포에서 확인
cat README.md                     # 옵션 설명
cat loop.s looping-race-nolock.s wait-for-me.s
```

주요 옵션: `-p 프로그램.s`, `-t 스레드 수`, `-i interrupt 간격(명령 수)`, `-r`(간격 무작위), `-s seed`, `-a 레지스터 초기값(스레드별 쉼표 구분)`, `-R 추적할 레지스터`, `-M 추적할 메모리 주소`, `-c`(정답 보기).

## 질문 요지

1. `loop.s`를 읽고 `./x86.py -p loop.s -t 1 -i 100 -R dx`에서 `%dx`가 어떻게 변하는지 예측 → `-c`로 확인.
2. `-t 2 -i 100 -a dx=3,dx=3 -R dx`: 스레드가 둘이면 `%dx` 값이 달라지나? race가 있나?
3. `-t 2 -i 3 -r -a dx=3,dx=3 -R dx`에 seed를 바꿔 가며: interrupt 빈도가 결과를 바꾸나?
4. `looping-race-nolock.s`(주소 2000의 공유 변수 x를 증가)를 1스레드로: `-t 1 -M 2000`일 때 x 값의 변화.
5. `-t 2 -a bx=3 -M 2000`: 각 스레드가 왜 3번 도나? 최종 x는?
6. `-t 2 -M 2000 -i 4 -r -s 0`(그리고 `-s 1`, `-s 2` …): interleaving만 보고 최종 x를 맞힐 수 있나? critical section은 정확히 어느 명령들인가?
7. `-a bx=1 -t 2 -M 2000 -i 1`, 그리고 `-i 2`, `-i 3` …: 어떤 간격에서 "정답"이 나오나?
8. `-a bx=100`으로 반복을 늘리면 어떤 `-i`가 정답을, 어떤 `-i`가 놀라운 결과를 내나?
9. `wait-for-me.s`를 `-a ax=1,ax=0 -R ax -M 2000`으로: 주소 2000은 어떤 용도인가? 최종값은?
10. 입력을 바꿔 `-a ax=0,ax=1`: 스레드 0은 무엇을 하나? `-i 1000`이면? CPU를 효율적으로 쓰나?

## Rust 확장 과제

`x86.py`의 핵심만 Rust로 짜 본다.

- `enum Instr { Load(usize), AddImm(i64), Store(usize), SubBx, TestBxJgt(usize), Halt }` 정도로 명령을 정의하고, 스레드마다 `struct Thread { pc: usize, ax: i64, bx: i64, done: bool }`(TCB에 해당)를 둔다.
- `fn run(prog: &[Instr], threads: &mut [Thread], mem: &mut [i64], interval: usize)`: 한 스레드를 `interval`개 명령만큼 실행하고 다음 스레드로 넘어가는 round-robin.
- `looping-race-nolock.s`에 해당하는 프로그램으로 `interval = 1..=6`, `bx = 1`, `bx = 100`일 때 최종 x를 표로 찍어 answers/homework.md의 손 계산과 비교한다.
- 이 시뮬레이터는 실제 스레드를 쓰지 않으므로 결과가 **결정적**이다. 실제 하드웨어 race와 무엇이 다른지 생각해 보라.
