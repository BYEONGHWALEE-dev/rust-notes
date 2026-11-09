// 과제 01 — 예제 4-3에 s, x를 사용하는 코드를 여기저기 넣어 보기
// 출처: 4.1 소유권이 뭔가요? > 소유권과 함수
//
// 할 일
// - 아래 main에 예제 4-3(takes_ownership, makes_copy)을 직접 타이핑한다.
// - main 곳곳에 println!("{}", s); / println!("{}", x); 를 넣고
//   어느 위치에서 컴파일 에러가 나는지, 에러 메시지가 무엇인지 기록한다.
//   1) takes_ownership(s) 호출 전
//   2) takes_ownership(s) 호출 후
//   3) makes_copy(x) 호출 후
// - 넣기 전에 결과를 먼저 예측해 적어 두고, cargo build 결과와 비교한다.
//
// 더 해 보기
// - takes_ownership(s.clone())으로 바꾸면 무엇이 달라지나?
// - takes_ownership이 String을 돌려주게 바꿔(예제 4-4 방식) s를 다시 쓸 수 있게 만든다.

fn main() {}
