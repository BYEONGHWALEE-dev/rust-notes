# OSTEP 39장 Interlude: Files and Directories — Rust 12장(I/O 프로젝트, minigrep)과 함께

## 다룰 OSTEP 장

| 장 | 영문 제목 | PDF 쪽(책 전체 PDF 기준) | 공식 무료 PDF |
|---|---|---|---|
| 39 | Interlude: Files and Directories | 459–477 | https://pages.cs.wisc.edu/~remzi/OSTEP/file-intro.pdf |

목차 페이지: https://pages.cs.wisc.edu/~remzi/OSTEP/

> **로드맵 위치**: 파일 시스템은 학습 로드맵의 **xv6 마일스톤 8**에서 본격적으로 다룬다(inode, 디렉토리, 블록 할당, log 기반 crash consistency를 xv6 코드로 구현). 여기서는 minigrep이 쓰는 `std::fs` 아래에 어떤 시스템 콜이 있는지, 파일 API의 의미(fd, offset, fsync, rename, link)만 잡는다.

## 왜 Rust 12장과 묶나

- minigrep의 `fs::read_to_string`은 내부적으로 `open` → `fstat` → `read` 반복 → `close`다. 12장에서 처음 실제 파일을 다루므로 그 밑의 OS API를 보기 좋은 시점이다.
- `File`은 fd의 유일한 소유자라 drop되면 close된다(RAII). `Read`/`Write`/`Seek`는 트레이트(10장)라 import해야 쓴다. `io::Result`는 9장의 -1/errno 대응을 그대로 잇는다.
- minigrep 결과를 파일로 저장하는 기능을 붙이면 "쓰다 죽으면 무엇이 남나"라는 OS 문제가 생긴다 → `sync_all` + `rename`으로 원자적 저장(problems/q05).

## 읽기 포인트

- **39.1 Files and Directories**: 파일 = inode 번호(low-level name)가 붙은 바이트 배열. 디렉토리 = (사용자가 읽는 이름 → inode 번호) 쌍의 목록. 디렉토리 트리.
- **39.3 Creating Files**: `open(O_CREAT|O_WRONLY|O_TRUNC, mode)`. 반환되는 file descriptor는 프로세스별 정수, 일종의 capability.
- **39.4 Reading and Writing Files**: `strace`로 `cat`을 보면 open → read 반복 → write → close. fd 0/1/2는 stdin/stdout/stderr. 짧은 read, EOF = 0.
- **39.5 Reading And Writing, But Not Sequentially**: `lseek(fd, offset, whence)`. offset은 open file table에 있고 lseek은 디스크 seek이 아니다.
- **39.6 Writing Immediately with fsync()**: write는 버퍼링된다. `fsync(fd)`가 디스크까지 강제. 새 파일이면 디렉토리도 fsync.
- **39.7 Renaming Files**: `rename`은 원자적. "임시 파일에 쓰고 fsync → rename"이 에디터의 안전한 저장 방식.
- **39.8 Getting Information About Files**: `stat`/`fstat`, inode에 든 메타데이터(크기, 링크 수, 권한, 시간).
- **39.9 Removing Files**: `rm`은 `unlink`를 부른다. 왜 이름이 unlink인지는 39.13에서.
- **39.10–39.12 Directories**: `mkdir`(`.`, `..` 자동 생성), `opendir/readdir/closedir`, `rmdir`(비어 있어야 함). 디렉토리에 직접 write는 못 한다.
- **39.13 Hard Links**: `link(old, new)` = 같은 inode에 이름 하나 더. reference count(링크 수)가 0이고 열린 fd가 없을 때 비로소 해제.
- **39.14 Symbolic Links**: 경로 문자열을 담은 별도 파일. 다른 파일 시스템도 가리킬 수 있고 dangling될 수 있다.
- **39.15 Making and Mounting a File System**: `mkfs`, `mount`로 여러 파일 시스템을 한 트리에 붙인다.

## 세션 진행안

### 세션 1 — fd, read/write/lseek, stat, link (39.1–39.5, 39.8–39.13)
1. 범위: OSTEP 39.1–39.5, 39.8–39.14, Rust 12.2(파일 읽기).
2. 설명: fd와 open file table, offset, inode와 이름의 분리. `examples/c/fs_basics.c`와 `examples/fs-basics`를 나란히 실행. `examples/offset-sharing`으로 open 두 번 vs dup(try_clone).
3. 문제: q01(출력 예측, C), q02(출력 예측), q03(컴파일될까?).
4. 피드백.
5. 3줄 요약.

### 세션 2 — fsync와 rename, minigrep 원자적 저장 (39.6–39.7)
1. 범위: OSTEP 39.6–39.7, Rust 12.3–12.6.
2. 설명: write는 요청일 뿐, fsync, rename의 원자성. `examples/c/atomic_save.c`, `examples/atomic-save`.
3. 문제: q04(C 대응), q05(구현, minigrep 연결 과제), q06(크래시 분석). 시간이 남으면 `homework/` 질문 1, 3.
4. 피드백.
5. 3줄 요약.

## 예제

C 예제: `cc -Wall -o /tmp/<이름> examples/c/<이름>.c && (cd /tmp && ./<이름>)` (현재 디렉토리에 임시 파일을 만들었다 지운다). Rust 예제: `cd examples/<이름> && cargo run`.

| 예제 | 무엇을 보여 주나 | 실행법 | 예상 출력 |
|---|---|---|---|
| [c/fs_basics.c](examples/c/fs_basics.c) | open/write/close, read/lseek(EOF=0), stat, link로 nlink 1→2→1, rmdir(비어 있지 않으면 ENOTEMPTY), readdir | 위 C 명령 | 실행함(clang, macOS): `open -> fd 3`, `lseek 6 -> 6, read -> 6 "world"`, `nlink=2` 후 같은 ino로 `nlink=1`, `readdir fsb_dir -> 3 entries` |
| [c/atomic_save.c](examples/c/atomic_save.c) | 임시 파일 + fsync + rename + 디렉토리 fsync | 위 C 명령 | 실행함: 저장할 때마다 ino가 바뀌고 `tmp left? no` |
| [c/dup_offset.c](examples/c/dup_offset.c) | open 두 번은 offset 따로, dup은 offset 공유 | 위 C 명령 | 실행함: `ab`, `ab`, `cd`, `ef` |
| [fs-basics](examples/fs-basics) | 위 fs_basics.c를 `std::fs`로. `MetadataExt::nlink/ino` | `cargo run` | [output.txt](examples/fs-basics/output.txt) |
| [atomic-save](examples/atomic-save) | `atomic_write(path, data) -> io::Result<()>`. rename 전 크래시 흉내 시 원본 유지 | `cargo run` | [output.txt](examples/atomic-save/output.txt) |
| [offset-sharing](examples/offset-sharing) | `File::open` 두 번 vs `try_clone`(dup) | `cargo run` | [output.txt](examples/offset-sharing/output.txt) |

> Rust 예제는 이 Mac에 Rust가 없어 실행하지 않았다. `output.txt`는 같은 동작의 C 예제 실행 결과에 맞춘 **예상 출력**이다.

## 문제

| 문제 | 유형 | 난이도 | OSTEP 절 | 정답 |
|---|---|---|---|---|
| [q01_lseek_predict.c](problems/q01_lseek_predict.c) | 출력 예측 (C) | ★★☆ | 39.4, 39.5 | [q01](answers/q01.md) |
| [q02_links_predict.rs](problems/q02_links_predict.rs) | 출력 예측 | ★★☆ | 39.9, 39.13 | [q02](answers/q02.md) |
| [q03_write_trait.rs](problems/q03_write_trait.rs) | 컴파일될까? | ★☆☆ | 39.3–39.4 + Rust 10.2 | [q03](answers/q03.md) |
| [q04_c_save_bugs.c](problems/q04_c_save_bugs.c) | C 대응 | ★★☆ | 39.3–39.7 | [q04](answers/q04.md) |
| [q05_minigrep_atomic_save.rs](problems/q05_minigrep_atomic_save.rs) | 구현 (minigrep 연결 과제) | ★★★ | 39.6, 39.7 + Rust 12장 | [q05](answers/q05.md) |
| [q06_crash_analysis.md](problems/q06_crash_analysis.md) | 계산(크래시 시나리오) | ★★★ | 39.6, 39.7 | [q06](answers/q06.md) |
| [homework](homework/README.md) | 코드 과제 | ★★☆ | 39장 Homework | [homework](answers/homework.md) |

## 3줄 요약

1. 
2. 
3. 
