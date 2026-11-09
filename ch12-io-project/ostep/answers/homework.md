# OSTEP 39장 Homework 풀이 방향

> 검증: 질문 1의 디렉토리 링크 수는 macOS(APFS)에서 `stat -f %l`로 실측함. 나머지는 풀이 방향만(코드 미실행).

## 질문 1 — Stat, 디렉토리 링크 수

실측(macOS, APFS):

| 상태 | 디렉토리 링크 수 |
|---|---|
| 빈 디렉토리 | 2 |
| 파일 1개 추가 | 3 |
| 하위 디렉토리 1개 추가 | 4 |
| 파일 1개 더 추가 | 5 |

- 전통적인 Unix 파일 시스템(Linux ext4 등): **2 + 하위 디렉토리 수**. 2는 부모 디렉토리에 있는 자기 이름과 자기 안의 `.`, 하위 디렉토리마다 그 안의 `..`이 하나씩 더한다. 파일은 디렉토리의 링크 수에 영향이 없다.
- APFS는 위 실측처럼 **파일을 추가해도 늘어난다**(2 + 항목 수처럼 보고). 디렉토리 링크 수의 의미는 파일 시스템마다 다르다는 것이 요점이다. Linux 서버(bh_dev 등)에서 같은 실험을 해 ext4 값과 비교할 것.

Rust 스케치:

```rust
use std::os::unix::fs::MetadataExt;
let m = std::fs::metadata(path)?;
println!("size={} blocks={} nlink={} ino={} mode={:o}", m.size(), m.blocks(), m.nlink(), m.ino(), m.mode());
```

`blocks()`는 512바이트 단위 블록 수다(파일 시스템 블록 크기는 `blksize()`).

## 질문 2 — ls

- 인자가 없으면 `env::current_dir()?`. `-l`이면 항목마다 `symlink_metadata`(링크 자체 정보)를 읽어 권한 문자열(`mode` 하위 9비트 → `rwxr-xr-x`), nlink, uid, gid, 크기를 출력한다.
- `read_dir`는 `.`, `..`을 주지 않고 순서도 보장하지 않는다. 정렬해서 출력한다.

## 질문 3 — tail

- 핵심은 파일 전체를 읽지 않는 것이다. 끝에서 블록(예: 4 KB)씩 앞으로 읽으며 `\n`을 센다. n+1번째 `\n`(파일이 `\n`으로 끝나면 마지막 `\n`은 빼고 센다)을 찾으면 그 다음 바이트부터 끝까지 출력한다.
- 걸리는 시간이 파일 크기가 아니라 출력할 줄 길이에 비례한다. `lseek`은 offset만 바꾸므로 공짜에 가깝다(OSTEP 39.5).

## 질문 4 — 재귀 탐색

- `fn walk(dir: &Path, depth: usize) -> io::Result<()>`: `read_dir` → 이름 출력 → `entry.file_type()?.is_dir()`이면 재귀.
- `file_type()`은 심볼릭 링크를 따라가지 않으므로 링크로 인한 순환을 피한다. 링크를 따라가려면 방문한 (dev, ino)를 `HashSet`에 기록한다(8장 컬렉션 재사용).
- `find` 흉내 옵션: `-name 패턴`(12장 `search`의 `contains` 재사용), `-type f|d`, `-maxdepth N`.
