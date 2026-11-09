# OSTEP 39장 Homework — 코드 과제 (stat, ls, tail, find)

39장 Homework는 시뮬레이터가 아니라 UNIX 유틸리티를 직접 짜 보는 코드 과제다. 이 레포가 쓰는 PDF(0.91판) 기준이며, ostep-homework 레포에 이 장 폴더가 있는지는 **레포에서 확인**한다(코드 과제라 시뮬레이터 없이 풀 수 있다). 풀이 방향과 실측 값은 [`../answers/homework.md`](../answers/homework.md).

## 질문 요지 (원문 39장 Homework, 한국어 요약)

1. **Stat**: `stat` 명령의 내 버전. 파일이나 디렉토리에 `stat()`을 불러 크기, 할당 블록 수, 링크 수 등을 출력하라. 디렉토리 안 항목 수가 바뀔 때 디렉토리의 링크 수는 어떻게 바뀌나?
2. **List Files**: 디렉토리의 파일 목록을 출력하라. `-l`이면 소유자, 그룹, 권한 등 `stat()` 정보를 함께. 디렉토리 인자가 없으면 현재 작업 디렉토리. (`stat`, `opendir`, `readdir`, `getcwd`)
3. **Tail**: 파일의 마지막 n줄을 출력하라. 효율적으로: 파일 끝 근처로 seek해서 블록을 읽고, n줄을 찾을 때까지 뒤로 간다. `mytail -n file`. (`stat`, `lseek`, `open`, `read`, `close`)
4. **Recursive Search**: 시작 지점(기본은 현재 디렉토리)부터 트리의 모든 파일·디렉토리 이름을 출력하라. 이후 `find`처럼 옵션을 붙여 다듬어라.

## C로 할 때

```sh
cc -Wall -o /tmp/mystat mystat.c && /tmp/mystat some_file
```

## Rust로 할 때 (12장 minigrep 구조 재사용)

| 질문 | Rust std | 비고 |
|---|---|---|
| 1 stat | `fs::metadata` / `fs::symlink_metadata`, `std::os::unix::fs::MetadataExt` (`size`, `blocks`, `nlink`, `mode`, `uid`, `gid`, `ino`) | `metadata`는 심볼릭 링크를 따라가고(`stat`), `symlink_metadata`는 안 따라간다(`lstat`) |
| 2 ls | `fs::read_dir`, `env::current_dir` (= getcwd), `PermissionsExt::mode` | 소유자 이름(uid → 이름)은 std에 없다. 숫자로 출력하면 된다 |
| 3 tail | `File::seek(SeekFrom::End(-k))`, `read` | 블록 단위로 뒤에서 앞으로 |
| 4 find | `fs::read_dir` 재귀, `file_type().is_dir()` | 심볼릭 링크 순환에 주의(`DirEntry::file_type`은 링크를 따라가지 않는다) |

## 확장 과제: Rust로 mytail 짜 보기

```text
mytail -n <N> <file>
```

- `Config::build`로 인자를 파싱한다(12.3과 같은 구조, 에러는 `Result<Config, &'static str>`).
- `File::seek(SeekFrom::End(-4096))`(파일이 더 작으면 `Start(0)`)부터 블록을 읽어 `\n` 개수를 센다. 부족하면 한 블록 더 앞으로 간다.
- 파일 끝이 `\n`으로 끝나는 경우와 아닌 경우를 모두 테스트한다(`#[cfg(test)]`, 11장).
- 10 GB짜리 파일에서도 빠른지 `fs::read_to_string` 버전과 비교해 이유를 적는다.
