<!-- 문제 q06 — 유형: 계산(크래시 시나리오 분석) | 난이도: ★★★ | OSTEP 39.6 fsync(), 39.7 Renaming Files -->
# q06. 저장 도중 전원이 꺼지면 무엇이 남나

`config.txt`에 지금 `v1`(완전한 옛 내용)이 디스크에 있다. 새 내용 `v2`로 바꾸는 방법 세 가지가 있다.

| 방법 | 단계 |
|---|---|
| (A) 제자리 덮어쓰기 | ① `open(config.txt, O_WRONLY \| O_TRUNC)` ② `write(v2)` ③ `close` |
| (B) rename만 | ① `open(config.txt.tmp, O_CREAT \| O_WRONLY \| O_TRUNC)` ② `write(v2)` ③ `close` ④ `rename(tmp, config.txt)` |
| (C) fsync + rename | (B)의 ②와 ③ 사이에 `fsync(tmp)`, ④ 뒤에 `fsync(디렉토리)` |

가정: `write`는 page cache에만 쓰고, 커널은 나중에 아무 순서로나 디스크에 내린다(fsync가 없으면 순서 보장 없음). rename은 메타데이터 연산이며 원자적이다.

1. 각 방법에서 단계 사이 어디서든 전원이 꺼질 수 있다고 할 때, 재부팅 후 `config.txt`의 내용으로 가능한 것을 모두 적어라. (보기: v1 / v2 / 빈 파일 / v2 일부 / 파일 없음)
2. (B)에서 "이름은 새 파일인데 내용이 빈 파일"이 가능한 이유를 디스크에 내려가는 순서로 설명하라.
3. (C)에서 디렉토리 fsync를 빼면 무엇이 보장되지 않나?
4. fsync는 비싸다(HDD면 수 ms, 디스크 캐시까지 비우면 더). 초당 1000번 설정을 저장하는 프로그램이라면 어떻게 비용을 줄이나? (OSTEP 7장 TIP의 단어 하나로)
