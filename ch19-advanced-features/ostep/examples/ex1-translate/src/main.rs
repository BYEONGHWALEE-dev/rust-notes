// ex1-translate — OSTEP 15.3 base and bounds + 18.1 선형 페이지 테이블(linear page table)
// 실행: cargo run
//
// Rust 19장 연결: VirtAddr / PhysAddr 를 newtype 으로 감싸서 가상 주소와 물리 주소를
// 섞어 쓰는 실수를 타입 수준에서 막는다(19.3 "뉴타입 패턴").
// C 커널에서는 둘 다 uint32_t/uint64_t 라서 컴파일러가 구분하지 못한다.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
struct VirtAddr(u32);

#[derive(Debug, Clone, Copy, PartialEq)]
struct PhysAddr(u32);

#[derive(Debug, Clone, Copy, PartialEq)]
enum Fault {
    OutOfBounds { va: u32, bounds: u32 },
    InvalidPage { vpn: u32 },
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Fault::OutOfBounds { va, bounds } => {
                write!(f, "fault: va {} >= bounds {}", va, bounds)
            }
            Fault::InvalidPage { vpn } => write!(f, "fault: VPN {} invalid", vpn),
        }
    }
}

/// 프로세스 하나의 base/bounds 레지스터 쌍. bounds는 "주소 공간 크기"로 해석한다(OSTEP 15.3의 첫 번째 방식).
struct BaseBounds {
    base: u32,
    bounds: u32,
}

impl BaseBounds {
    fn translate(&self, va: VirtAddr) -> Result<PhysAddr, Fault> {
        if va.0 >= self.bounds {
            return Err(Fault::OutOfBounds {
                va: va.0,
                bounds: self.bounds,
            });
        }
        Ok(PhysAddr(self.base + va.0))
    }
}

/// VPN을 인덱스로 쓰는 배열. None 이 valid bit = 0 에 해당한다.
struct LinearPageTable {
    offset_bits: u32,
    entries: Vec<Option<u32>>,
}

impl LinearPageTable {
    fn translate(&self, va: VirtAddr) -> Result<PhysAddr, Fault> {
        let offset_mask = (1u32 << self.offset_bits) - 1;
        let vpn = va.0 >> self.offset_bits;
        let offset = va.0 & offset_mask;
        match self.entries.get(vpn as usize) {
            Some(&Some(pfn)) => Ok(PhysAddr((pfn << self.offset_bits) | offset)),
            // 테이블 밖(None)이든 invalid 항목(Some(&None))이든 같은 fault 로 처리한다.
            _ => Err(Fault::InvalidPage { vpn }),
        }
    }
}

fn show(label: &str, va: VirtAddr, result: Result<PhysAddr, Fault>) {
    match result {
        Ok(pa) => println!("{}: va {:>5} -> pa {:>5}", label, va.0, pa.0),
        Err(e) => println!("{}: va {:>5} -> {}", label, va.0, e),
    }
}

fn main() {
    const KB: u32 = 1024;

    // OSTEP 15.3 "Example Translations": 4KB 주소 공간을 물리 16KB에 올린 경우
    let mmu = BaseBounds {
        base: 16 * KB,
        bounds: 4 * KB,
    };
    for va in [0, KB, 3000, 4400] {
        show("base-bounds", VirtAddr(va), mmu.translate(VirtAddr(va)));
    }

    // OSTEP 그림 18.2: 64바이트 주소 공간, 16바이트 페이지, VPN 0..3 -> PFN 3, 7, 5, 2
    let pt = LinearPageTable {
        offset_bits: 4,
        entries: vec![Some(3), Some(7), Some(5), Some(2)],
    };
    for va in [21, 0, 63, 64] {
        show("linear-pt  ", VirtAddr(va), pt.translate(VirtAddr(va)));
    }

    // 아래 줄의 주석을 풀면 컴파일 에러(E0308): PhysAddr 자리에 VirtAddr 를 넣을 수 없다.
    // let wrong: PhysAddr = VirtAddr(21);
}
