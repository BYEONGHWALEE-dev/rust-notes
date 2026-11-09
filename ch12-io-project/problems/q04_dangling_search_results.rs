// 문제 q04 — 유형: C 대응 | 난이도: ★★★ | 관련 절: 12.4 테스트 주도 개발로 라이브러리 기능 개발하기
// 실행: rustc --edition 2021 q04_dangling_search_results.rs && ./q04_dangling_search_results
// 질문:
//   (1) 아래 C 코드는 search가 contents 버퍼 안을 가리키는 포인터 배열을 돌려주는 구현이다.
//       main의 마지막 for 루프에서 무슨 일이 생길 수 있는가? 그 버그의 이름은?
//   (2) 같은 일을 하는 아래 Rust 코드는 컴파일될까? 안 된다면 어느 줄에서 어떤 에러가 나는가?
//   (3) Rust의 search 시그니처 중 어느 부분이 이 버그를 막는 근거가 되는가?
//
//   #include <stdio.h>
//   #include <stdlib.h>
//   #include <string.h>
//
//   /* contents의 각 줄 시작 위치를 results에 담는다. 줄 끝 '\n'을 '\0'으로 바꾼다. */
//   static size_t search(const char *query, char *contents, char **results) {
//       size_t n = 0;
//       for (char *line = strtok(contents, "\n"); line; line = strtok(NULL, "\n")) {
//           if (strstr(line, query)) results[n++] = line;
//       }
//       return n;
//   }
//
//   int main(void) {
//       char *results[16];
//       char *contents = strdup("Rust:\nsafe, fast, productive.\nPick three.\nTrust me.");
//       size_t n = search("rust", contents, results);
//
//       free(contents);                      /* 다음 파일을 읽기 전에 버퍼를 비운다 */
//       contents = strdup("next file");
//
//       for (size_t i = 0; i < n; i++) printf("%s\n", results[i]);
//       free(contents);
//       return 0;
//   }

fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let mut results = Vec::new();

    for line in contents.lines() {
        if line.contains(query) {
            results.push(line);
        }
    }

    results
}

fn main() {
    let mut contents = String::from("Rust:\nsafe, fast, productive.\nPick three.\nTrust me.");
    let results = search("rust", &contents);

    contents = String::from("next file");

    for line in results {
        println!("{line}");
    }
    println!("{contents}");
}
