// ex1-segment-translate — OSTEP 16.1 base/bounds per segment, 16.2 세그먼트 선택 비트,
// 16.3 음수 방향으로 자라는 stack, 16.4 protection bits (그림 16.5 설정)
// 실행: cargo run
//
// 설정: 14비트 VA = 상위 2비트 segment + 하위 12비트 offset. 세그먼트 최대 크기 4KB.
//   00 code  base 32KB size 2KB  +방향 r-x
//   01 heap  base 34KB size 2KB  +방향 rw-
//   11 stack base 28KB size 2KB  -방향 rw-
//   10 은 쓰지 않는 세그먼트
//
// Rust 18장 연결: 세그먼트 선택은 match + @ 바인딩, bounds 검사는 매치 가드,
// 권한 검사는 구조체 해체(Prot { write: true, .. }) 와 | 다중 패턴으로 쓴다.

use std::fmt;

const SEG_SHIFT: u32 = 12;
const OFFSET_MASK: u32 = 0xFFF;
const MAX_SEG_SIZE: i64 = 1 << SEG_SHIFT; // 4KB
const KB: u32 = 1024;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Access {
    Read,
    Write,
    Exec,
}

#[derive(Clone, Copy)]
struct Prot {
    read: bool,
    write: bool,
    exec: bool,
}

#[derive(Clone, Copy)]
struct SegReg {
    name: &'static str,
    base: u32,
    size: u32,
    grows_positive: bool,
    prot: Prot,
}

#[derive(Debug, PartialEq)]
enum Fault {
    Unused { seg: u32 },
    OutOfBounds { seg: &'static str, offset: i64 },
    Protection { seg: &'static str, access: Access },
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Fault::Unused { seg } => write!(f, "SEGFAULT (segment {:02b} unused)", seg),
            Fault::OutOfBounds { seg, offset } => {
                write!(f, "SEGFAULT ({} offset {} out of bounds)", seg, offset)
            }
            Fault::Protection { seg, access } => {
                write!(f, "PROTECTION_FAULT ({:?} on {})", access, seg)
            }
        }
    }
}

struct Mmu {
    code: SegReg,
    heap: SegReg,
    stack: SegReg,
}

impl Mmu {
    fn translate(&self, va: u32, access: Access) -> Result<u32, Fault> {
        // 16.2: 상위 2비트로 세그먼트 레지스터를 고른다(explicit approach)
        let reg = match (va >> SEG_SHIFT) & 0b11 {
            0b00 => self.code,
            0b01 => self.heap,
            0b11 => self.stack,
            seg @ 0b10 => return Err(Fault::Unused { seg }),
            _ => unreachable!("2비트로 마스크했으므로 0..=3 만 나온다"),
        };

        // 16.3: 음수 방향 세그먼트는 offset 에서 최대 세그먼트 크기를 뺀 음수 offset 을 쓴다
        let raw = (va & OFFSET_MASK) as i64;
        let offset = if reg.grows_positive {
            raw
        } else {
            raw - MAX_SEG_SIZE
        };

        let size = reg.size as i64;
        let in_bounds = match offset {
            o if o >= 0 => o < size,
            o => -o <= size, // stack 은 [base - size, base) 를 쓴다
        };
        if !in_bounds {
            return Err(Fault::OutOfBounds {
                seg: reg.name,
                offset,
            });
        }

        // 16.4: protection bits
        match (access, reg.prot) {
            (Access::Read, Prot { read: true, .. })
            | (Access::Write, Prot { write: true, .. })
            | (Access::Exec, Prot { exec: true, .. }) => Ok((reg.base as i64 + offset) as u32),
            (access, _) => Err(Fault::Protection {
                seg: reg.name,
                access,
            }),
        }
    }
}

fn main() {
    let rx = Prot {
        read: true,
        write: false,
        exec: true,
    };
    let rw = Prot {
        read: true,
        write: true,
        exec: false,
    };
    let mmu = Mmu {
        code: SegReg {
            name: "code",
            base: 32 * KB,
            size: 2 * KB,
            grows_positive: true,
            prot: rx,
        },
        heap: SegReg {
            name: "heap",
            base: 34 * KB,
            size: 2 * KB,
            grows_positive: true,
            prot: rw,
        },
        stack: SegReg {
            name: "stack",
            base: 28 * KB,
            size: 2 * KB,
            grows_positive: false,
            prot: rw,
        },
    };

    let requests = [
        (100, Access::Exec),      // 16.1 본문 예: 32868
        (4200, Access::Read),     // 16.2 본문 예: 34920
        (7 * KB, Access::Read),   // heap 끝 너머
        (15 * KB, Access::Write), // 16.3 본문 예: 27KB
        (0x3800, Access::Read),   // stack 의 가장 낮은 주소(14KB)
        (0x37FF, Access::Read),   // 그 바로 아래
        (0x3FFF, Access::Read),   // stack 의 가장 높은 주소
        (0x2000, Access::Read),   // segment 10
        (100, Access::Write),     // code 에 쓰기
    ];

    for (va, access) in requests {
        // 파생 Debug 는 폭 지정을 무시하므로 문자열로 만든 뒤 정렬한다
        let access_name = format!("{:?}", access);
        let outcome = match mmu.translate(va, access) {
            Ok(pa) => format!("pa {:>5} ({}KB + {})", pa, pa / KB, pa % KB),
            Err(e @ Fault::Protection { .. }) => format!("{}  <- r-x 세그먼트", e),
            Err(e) => format!("{}", e),
        };
        println!("va {:>5} ({:#06x}) {:<5} -> {}", va, va, access_name, outcome);
    }
}
