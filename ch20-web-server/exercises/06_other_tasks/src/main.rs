// 과제 06 — ThreadPool로 웹 요청 말고 다른 작업 수행하기 (20.3 정리 직전의 개선 아이디어)
//
// 시작 코드: examples/no-listing-07-final-code/src/lib.rs 를 이 디렉토리의 src/lib.rs로 복사한다.
//            (Cargo.toml의 package 이름이 hello이므로 이 파일에서 `use hello::ThreadPool;`로 쓸 수 있다.)
//
// 요구사항:
// - 네트워크 없이 CPU 작업을 ThreadPool로 나눠 처리하는 프로그램을 이 파일에 작성한다.
//   예: 0..100_000 범위를 여러 조각으로 나눠 소수 개수 세기, 여러 파일 줄 수 세기 등.
// - 각 작업의 결과를 채널로 main에 모으고, 최종 결과를 출력한다.
// - 결과 출력 순서가 실행마다 같도록 만든다.

fn main() {}
