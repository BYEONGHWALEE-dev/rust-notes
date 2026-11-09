// ex2-pte-sv39 — OSTEP 18.3 PTE 비트(그림 18.5 x86 PTE) + RISC-V Sv39 미리 보기
// 실행: cargo run
//
// [Sv39 미리 보기] xv6 포팅 마일스톤 4(페이지 테이블)에서 그대로 쓸 비트 배치다.
//   PTE(64비트): V=0 R=1 W=2 X=3 U=4 G=5 A=6 D=7, RSW=8..9, PPN=10..53 (44비트)
//   VA(39비트) : offset=0..11, VPN[0]=12..20, VPN[1]=21..29, VPN[2]=30..38
//   R=W=X=0 이고 V=1 이면 다음 단계 테이블을 가리키는 PTE, 하나라도 1이면 leaf PTE.
//   xv6 C 매크로 PA2PTE / PTE2PA / PX 를 Rust 메서드로 옮긴 꼴이다.
//
// Rust 19장 연결: newtype(struct Pte(u64)) + 연관 상수(associated const)로 플래그를 묶는다.
// 또 Rust 에서는 `a & b != 0` 이 `(a & b) != 0` 으로 파싱된다(C 와 반대). 그래도 읽기 쉽게 괄호를 쓴다.

use std::fmt;

// ---------- OSTEP 그림 18.5: x86 32비트 PTE ----------
fn decode_x86_pte(pte: u32) -> String {
    let names = [
        (0, "P"),
        (1, "R/W"),
        (2, "U/S"),
        (3, "PWT"),
        (4, "PCD"),
        (5, "A"),
        (6, "D"),
        (7, "PAT"),
        (8, "G"),
    ];
    let mut set = Vec::new();
    for (bit, name) in names {
        if (pte >> bit) & 1 == 1 {
            set.push(name);
        }
    }
    format!("PFN={:#x} flags=[{}]", pte >> 12, set.join(" "))
}

// ---------- Sv39 PTE ----------
#[derive(Clone, Copy, PartialEq, Eq)]
struct Pte(u64);

impl Pte {
    const V: u64 = 1 << 0;
    const R: u64 = 1 << 1;
    const W: u64 = 1 << 2;
    const X: u64 = 1 << 3;
    const U: u64 = 1 << 4;
    const G: u64 = 1 << 5;
    const A: u64 = 1 << 6;
    const D: u64 = 1 << 7;
    const FLAG_MASK: u64 = 0x3FF;
    const PPN_MASK: u64 = (1 << 44) - 1;

    /// xv6: PA2PTE(pa) | flags
    fn new(pa: u64, flags: u64) -> Pte {
        Pte((((pa >> 12) & Self::PPN_MASK) << 10) | (flags & Self::FLAG_MASK))
    }

    fn ppn(self) -> u64 {
        (self.0 >> 10) & Self::PPN_MASK
    }

    /// xv6: PTE2PA(pte)
    fn pa(self) -> u64 {
        self.ppn() << 12
    }

    fn has(self, flag: u64) -> bool {
        (self.0 & flag) != 0
    }

    fn is_leaf(self) -> bool {
        self.has(Self::V) && (self.0 & (Self::R | Self::W | Self::X)) != 0
    }
}

impl fmt::Display for Pte {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let names = [
            (Pte::V, 'v'),
            (Pte::R, 'r'),
            (Pte::W, 'w'),
            (Pte::X, 'x'),
            (Pte::U, 'u'),
            (Pte::G, 'g'),
            (Pte::A, 'a'),
            (Pte::D, 'd'),
        ];
        let mut s = String::new();
        for (bit, c) in names {
            s.push(if self.has(bit) { c } else { '-' });
        }
        write!(f, "pte={:#018x} ppn={:#x} flags={}", self.0, self.ppn(), s)
    }
}

/// xv6: PX(level, va). level 2가 최상위.
fn px(level: u32, va: u64) -> u64 {
    (va >> (12 + 9 * level)) & 0x1FF
}

/// Sv39 는 bit 63..39 가 bit 38 과 같아야 한다(canonical). 아니면 page fault.
fn is_canonical(va: u64) -> bool {
    let top = va >> 38; // 26비트
    top == 0 || top == (1 << 26) - 1
}

fn main() {
    println!("[x86] 0x00012067 -> {}", decode_x86_pte(0x0001_2067));

    let leaf = Pte::new(0x8020_1000, Pte::V | Pte::R | Pte::W | Pte::A | Pte::D);
    println!("[sv39] leaf    {}", leaf);
    println!("       pa={:#x} is_leaf={}", leaf.pa(), leaf.is_leaf());

    let branch = Pte::new(0x8000_3000, Pte::V);
    println!("[sv39] branch  {}", branch);
    println!("       pa={:#x} is_leaf={}", branch.pa(), branch.is_leaf());

    // xv6 의 TRAMPOLINE(= MAXVA - PGSIZE, MAXVA = 1 << 38) 과 KERNBASE 근처 주소
    for va in [0x3F_FFFF_F000u64, 0x8000_1234] {
        println!(
            "[sv39] va={:#012x} VPN[2]={} VPN[1]={} VPN[0]={} offset={:#x} canonical={}",
            va,
            px(2, va),
            px(1, va),
            px(0, va),
            va & 0xFFF,
            is_canonical(va)
        );
    }
    println!("[sv39] va=0x8000000000 canonical={}", is_canonical(0x80_0000_0000));
}
