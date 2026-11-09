// ex3-multilevel-walk — OSTEP 20.3 Multi-level Page Tables, 그림 20.4·20.5·20.6
// 실행: cargo run
//
// 설정(OSTEP 그림 20.4): 16KB 주소 공간, 64바이트 페이지 -> VA 14비트 = VPN 8비트 + offset 6비트.
// VPN 상위 4비트 = page directory index, 하위 4비트 = page table index.
// PDE/PTE 는 4바이트이고, 이 예제에서 정한 비트 배치는 다음과 같다(OSTEP 은 배치를 정하지 않는다).
//   bit 31 = valid, bit 8..10 = prot(r=1, w=2, x=4), bit 0..7 = PFN
// 물리 메모리는 Vec<u32> 로 흉내 내고, 페이지 테이블을 읽을 때마다 메모리 참조 횟수를 센다.

use std::fmt;

const OFFSET_BITS: u32 = 6;
const PAGE_SIZE: u32 = 1 << OFFSET_BITS;
const ENTRY_SIZE: u32 = 4;
const NUM_FRAMES: u32 = 128; // 128 * 64B = 8KB 물리 메모리

const VALID: u32 = 1 << 31;
const PFN_MASK: u32 = 0xFF;
const PROT_R: u32 = 1;
const PROT_W: u32 = 2;
const PROT_X: u32 = 4;

struct PhysMem {
    words: Vec<u32>,
    reads: u32,
}

impl PhysMem {
    fn new() -> PhysMem {
        PhysMem {
            words: vec![0; (NUM_FRAMES * PAGE_SIZE / 4) as usize],
            reads: 0,
        }
    }

    fn read_word(&mut self, pa: u32) -> u32 {
        self.reads += 1;
        self.words[(pa / 4) as usize]
    }

    fn write_word(&mut self, pa: u32, value: u32) {
        self.words[(pa / 4) as usize] = value;
    }

    /// frame 번째 페이지의 index 번째 항목에 PDE/PTE 를 써 넣는다(OS 가 테이블을 만드는 단계).
    fn set_entry(&mut self, frame: u32, index: u32, pfn: u32, prot: u32) {
        let addr = frame * PAGE_SIZE + index * ENTRY_SIZE;
        self.write_word(addr, VALID | (prot << 8) | pfn);
    }
}

enum WalkError {
    PdeInvalid { pd_index: u32 },
    PteInvalid { pt_index: u32 },
    Protection { have: u32, want: u32 },
}

impl fmt::Display for WalkError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            WalkError::PdeInvalid { pd_index } => {
                write!(f, "SEGFAULT (PDE[{}] invalid)", pd_index)
            }
            WalkError::PteInvalid { pt_index } => {
                write!(f, "SEGFAULT (PTE[{}] invalid)", pt_index)
            }
            WalkError::Protection { have, want } => {
                write!(f, "PROTECTION_FAULT (prot {:03b}, want {:03b})", have, want)
            }
        }
    }
}

/// 그림 20.6 의 TLB miss 경로를 그대로 따른다(TLB 는 ex4 에서 따로 다룬다).
fn translate(mem: &mut PhysMem, pdbr: u32, va: u32, want: u32) -> Result<u32, WalkError> {
    let vpn = va >> OFFSET_BITS;
    let offset = va & (PAGE_SIZE - 1);
    let pd_index = (vpn >> 4) & 0xF;
    let pt_index = vpn & 0xF;

    let pde_addr = pdbr * PAGE_SIZE + pd_index * ENTRY_SIZE;
    let pde = mem.read_word(pde_addr);
    if (pde & VALID) == 0 {
        return Err(WalkError::PdeInvalid { pd_index });
    }

    // PDE.PFN 을 SHIFT 만큼 밀어 page-of-page-table 의 시작 주소를 만든다(OSTEP PTEAddr 식).
    let pte_addr = ((pde & PFN_MASK) << OFFSET_BITS) + pt_index * ENTRY_SIZE;
    let pte = mem.read_word(pte_addr);
    if (pte & VALID) == 0 {
        return Err(WalkError::PteInvalid { pt_index });
    }

    let have = (pte >> 8) & 0x7;
    if (have & want) != want {
        return Err(WalkError::Protection { have, want });
    }
    Ok(((pte & PFN_MASK) << OFFSET_BITS) | offset)
}

fn main() {
    let mut mem = PhysMem::new();
    let pdbr = 108; // page directory 가 놓인 frame (OSTEP 은 위치를 정하지 않았다)

    // 그림 20.5: PD[0] -> frame 100, PD[15] -> frame 101, 나머지 PDE 는 invalid
    mem.set_entry(pdbr, 0, 100, 0);
    mem.set_entry(pdbr, 15, 101, 0);
    // frame 100: VPN 0..15 중 code(0,1)와 heap(4,5)
    mem.set_entry(100, 0, 10, PROT_R | PROT_X);
    mem.set_entry(100, 1, 23, PROT_R | PROT_X);
    mem.set_entry(100, 4, 80, PROT_R | PROT_W);
    mem.set_entry(100, 5, 59, PROT_R | PROT_W);
    // frame 101: VPN 240..255 중 stack(254, 255)
    mem.set_entry(101, 14, 55, PROT_R | PROT_W);
    mem.set_entry(101, 15, 45, PROT_R | PROT_W);

    let requests = [
        (0x3F80, PROT_R, "load  stack VPN 254 (OSTEP 본문 예)"),
        (0x0040, PROT_X, "fetch code  VPN 1"),
        (0x0105, PROT_W, "store heap  VPN 4"),
        (0x3FFF, PROT_R, "load  stack VPN 255 마지막 바이트"),
        (0x0080, PROT_R, "load  VPN 2 (PTE invalid)"),
        (0x2000, PROT_R, "load  VPN 128 (PDE invalid)"),
        (0x0010, PROT_W, "store code  VPN 0 (r-x 에 쓰기)"),
    ];

    for (va, want, label) in requests {
        let before = mem.reads;
        let result = translate(&mut mem, pdbr, va, want);
        let refs = mem.reads - before;
        match result {
            Ok(pa) => println!("{:#06x} -> {:#06x}  PT refs={}  {}", va, pa, refs, label),
            Err(e) => println!("{:#06x} -> {}  PT refs={}  {}", va, e, refs, label),
        }
    }

    let valid_pdes = (0..16u32)
        .filter(|&i| (mem.words[((pdbr * PAGE_SIZE + i * ENTRY_SIZE) / 4) as usize] & VALID) != 0)
        .count();
    println!(
        "page-table memory: linear = 16 pages, two-level = {} pages (PD 1 + PT {})",
        1 + valid_pdes,
        valid_pdes
    );
}
