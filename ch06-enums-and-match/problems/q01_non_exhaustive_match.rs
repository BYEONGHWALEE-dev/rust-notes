// 문제 q01 — 유형: 컴파일될까? | 난이도: ★☆☆ | 관련 절: 6.2 match 제어 흐름 구조
// 질문: 이 코드는 컴파일될까? 안 된다면 몇 번째 줄에서 왜?
enum Direction {
    North,
    East,
    South,
    West,
}

fn turn_right(d: Direction) -> Direction {
    match d {
        Direction::North => Direction::East,
        Direction::East => Direction::South,
        Direction::South => Direction::West,
    }
}

fn main() {
    let d = turn_right(Direction::North);
    match d {
        Direction::East => println!("east"),
        _ => println!("other"),
    }
}
