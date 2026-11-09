// 문제 q05 — 유형: 구현 | 난이도: ★★☆ | OSTEP 16.3 What About The Stack? (segmentation.py 모델) / Rust 18.3 매치 가드
// 질문: segmentation.py 와 같은 2-세그먼트 MMU 의 translate 를 채워라.
//   - 주소 공간 아래 절반(VA < asize / 2)은 segment 0, +방향: VA < limit0 이면 PA = base0 + VA
//   - 위 절반은 segment 1, -방향: VA >= asize - limit1 이면 PA = base1 - (asize - VA)
//   - 범위 밖이면 Err(Violation { segment }) 를 돌려준다.
//   - if/else 사슬 대신 match 하나(튜플 패턴 + 매치 가드)로 써 보라.
//   main 의 assert 는 problems/q02 의 정답과 같다.
// 확인: rustc --edition 2021 q05_two_segment_mmu.rs && ./q05_two_segment_mmu
//       todo!() 를 채우기 전에는 컴파일은 되지만(unused 경고) 실행하면 panic 한다.

#[derive(Debug, PartialEq)]
struct Violation {
    segment: u32,
}

struct Config {
    asize: u32,
    base0: u32,
    limit0: u32,
    base1: u32,
    limit1: u32,
}

fn translate(cfg: &Config, va: u32) -> Result<u32, Violation> {
    todo!()
}

fn main() {
    // segmentation.py -a 1k -p 16k -b 1000 -l 300 -B 4000 -L 200
    let cfg = Config {
        asize: 1024,
        base0: 1000,
        limit0: 300,
        base1: 4000,
        limit1: 200,
    };
    let cases = [
        (0, Ok(1000)),
        (299, Ok(1299)),
        (300, Err(Violation { segment: 0 })),
        (511, Err(Violation { segment: 0 })),
        (512, Err(Violation { segment: 1 })),
        (823, Err(Violation { segment: 1 })),
        (824, Ok(3800)),
        (900, Ok(3876)),
        (1023, Ok(3999)),
    ];
    for (va, expected) in cases {
        let got = translate(&cfg, va);
        println!("va {:>4} -> {:?}", va, got);
        assert_eq!(got, expected);
    }
    println!("all ok");
}
