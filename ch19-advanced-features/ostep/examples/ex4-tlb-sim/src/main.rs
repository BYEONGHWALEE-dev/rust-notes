// ex4-tlb-sim — OSTEP 19.1 TLB Basic Algorithm, 19.2 그림 19.2 배열 접근, 19.5 context switch, 19.6 LRU
// 실행: cargo run
//
// TLB 는 작은 Vec(완전 연관, fully associative) 로, 페이지 테이블은 HashMap<VPN, PFN> 으로 흉내 낸다.
// TLB 의 Vec 는 앞쪽이 가장 오래 안 쓴(LRU) 항목, 뒤쪽이 가장 최근에 쓴 항목이다.
//
// Rust 19장 연결: 교체 정책을 함수 포인터(fn 타입, 19.5 "함수 포인터")로 바꿔 끼운다.

use std::collections::HashMap;

/// 꽉 찬 TLB 에서 내보낼 항목의 index 를 고른다. tick 은 지금까지의 접근 횟수(가짜 난수용).
type Victim = fn(len: usize, tick: u64) -> usize;

fn lru_victim(_len: usize, _tick: u64) -> usize {
    0 // 맨 앞이 가장 오래 안 쓴 항목
}

fn pseudo_random_victim(len: usize, tick: u64) -> usize {
    // 외부 crate(rand) 없이 쓰는 간단한 LCG. 결과는 결정적이다.
    let x = tick.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    ((x >> 33) as usize) % len
}

struct Tlb {
    capacity: usize,
    entries: Vec<(u32, u32)>, // (VPN, PFN)
    victim: Victim,
    tick: u64,
}

impl Tlb {
    fn new(capacity: usize, victim: Victim) -> Tlb {
        Tlb {
            capacity,
            entries: Vec::new(),
            victim,
            tick: 0,
        }
    }

    fn lookup(&mut self, vpn: u32) -> Option<u32> {
        self.tick += 1;
        let pos = self.entries.iter().position(|&(v, _)| v == vpn)?;
        let entry = self.entries.remove(pos);
        self.entries.push(entry); // 최근 사용으로 갱신
        Some(entry.1)
    }

    fn insert(&mut self, vpn: u32, pfn: u32) {
        if self.entries.len() == self.capacity {
            let i = (self.victim)(self.entries.len(), self.tick);
            self.entries.remove(i);
        }
        self.entries.push((vpn, pfn));
    }

    /// context switch 때 valid bit 를 모두 0 으로 만드는 것과 같다(19.5).
    fn flush(&mut self) {
        self.entries.clear();
    }
}

/// va 목록을 차례로 접근하고 hit/miss 를 "H"/"M" 문자열로 돌려준다.
fn run(tlb: &mut Tlb, page_table: &HashMap<u32, u32>, offset_bits: u32, vas: &[u32]) -> String {
    let mut trace = String::new();
    for &va in vas {
        let vpn = va >> offset_bits;
        match tlb.lookup(vpn) {
            Some(_pfn) => trace.push('H'),
            None => {
                // TLB miss: 페이지 테이블을 보고 TLB 에 넣은 뒤 명령을 다시 실행한다(그림 19.1).
                let pfn = match page_table.get(&vpn) {
                    Some(&pfn) => pfn,
                    None => panic!("VPN {} not mapped: segmentation fault", vpn),
                };
                tlb.insert(vpn, pfn);
                trace.push('M');
            }
        }
    }
    trace
}

fn report(label: &str, trace: &str) {
    let hits = trace.chars().filter(|&c| c == 'H').count();
    let rate = 100.0 * hits as f64 / trace.len() as f64;
    println!("{:<28} {:<16} hit rate {:5.1}%", label, trace, rate);
}

fn main() {
    // 그림 19.2: 8비트 VA, 16바이트 페이지(offset 4비트), int 10개 배열이 VA 100 에서 시작
    let mut page_table = HashMap::new();
    for vpn in 0..16u32 {
        page_table.insert(vpn, vpn + 100); // PFN 값 자체는 hit rate 와 무관하다
    }
    let array: Vec<u32> = (0..10).map(|i| 100 + 4 * i).collect();

    let mut tlb = Tlb::new(4, lru_victim);
    report("fig19.2 1st pass", &run(&mut tlb, &page_table, 4, &array));
    report("fig19.2 2nd pass", &run(&mut tlb, &page_table, 4, &array));
    tlb.flush();
    report("after flush (ctx switch)", &run(&mut tlb, &page_table, 4, &array));

    // 19.6: 크기 4 인 LRU TLB 로 5 페이지를 돌면 매번 miss
    let loop5: Vec<u32> = (0..3).flat_map(|_| (0..5u32).map(|vpn| vpn << 4)).collect();
    let mut lru = Tlb::new(4, lru_victim);
    report("LRU, 4 entries, 5 pages x3", &run(&mut lru, &page_table, 4, &loop5));
    let mut rnd = Tlb::new(4, pseudo_random_victim);
    report("RND, 4 entries, 5 pages x3", &run(&mut rnd, &page_table, 4, &loop5));
}
