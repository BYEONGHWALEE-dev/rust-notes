# 31장 Homework 풀이 (요지)

> 검증: 미실행. 뼈대 파일을 보지 않고 쓴 일반 해법이다. 파일의 구조에 맞춰 옮길 것. (`sem_wait` = W, `sem_post` = P)

1. fork-join: `s = 0`. 자식 끝에서 P(s), 부모는 create 뒤 W(s).
2. rendezvous: `a = 0`, `b = 0`. 스레드 1: P(a); W(b). 스레드 2: P(b); W(a). (둘 다 W 먼저 하면 deadlock)
3. barrier(N): `count = 0`(락 `m` = 1로 보호), `turnstile = 0`.
   ```
   W(m); count++; if (count == N) P(turnstile); P(m);
   W(turnstile); P(turnstile);   // 한 명씩 통과하며 다음 사람을 들여보냄
   ```
   한 번 쓰는 barrier. 재사용하려면 turnstile 두 개(두 단계)가 필요하다.
4. reader-writer: 본문 그림 31.13(= `examples/semaphore`의 `RwSem`).
5. nostarve: 세마포어 `turnstile = 1`을 추가. reader와 writer 모두 진입 전에 W(turnstile); P(turnstile)을 거치고, writer는 writelock을 얻을 때까지 turnstile을 쥔 채 있는다 → writer가 기다리기 시작하면 새 reader가 줄 앞을 가로챌 수 없다.
6. mutex-nostarve: Morris의 알고리즘(세마포어 3개, 대기실 두 개)이 알려진 해법. Little Book of Semaphores의 "No-starve mutex" 절 참고.
