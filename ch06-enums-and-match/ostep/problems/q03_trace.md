<!-- 문제 q03 — 유형: 계산 | 난이도: ★★☆ | OSTEP 4.4 그림 4.3·4.4 Tracing Process State -->
# q03 — 상태 트레이스 손 계산

`examples/trace-sim`과 같은 규칙으로 트레이스 표를 손으로 채워라.

- 한 칸 = 시간 1. 명령 하나(`cpu` 또는 `io`)가 한 칸을 쓴다.
- `io`를 실행한 칸 다음부터 **2칸** 동안 Blocked. 그다음 칸 시작에 Ready가 된다(바로 Running이 아님).
- Running인 프로세스가 없으면 Ready 중 **번호가 가장 작은** 프로세스를 고른다. Running 중인 프로세스는 끝나거나 I/O를 시작할 때까지 계속 돈다.
- 프로그램:
  - P0: `cpu, io, cpu`
  - P1: `cpu, cpu, cpu`
  - P2: `cpu, cpu`

질문:

1. 아래 표를 끝까지 채워라(끝난 프로세스는 `-`).

   | Time | P0 | P1 | P2 | Notes |
   |---|---|---|---|---|
   | 1 | | | | |
   | … | | | | |

2. 총 몇 칸 걸리나? CPU 사용률(CPU가 명령을 실행한 칸 / 전체 칸)은?
3. I/O를 시작해도 다른 프로세스로 **전환하지 않는** 정책(process-run.py의 `SWITCH_ON_END`)이면 총 몇 칸, CPU 사용률은?
4. I/O가 끝나면 그 프로세스를 **즉시** Running으로 만드는 정책(`IO_RUN_IMMEDIATE`, 지금 Running인 프로세스는 Ready로)이면 표가 어떻게 바뀌나? 총 칸 수는?
