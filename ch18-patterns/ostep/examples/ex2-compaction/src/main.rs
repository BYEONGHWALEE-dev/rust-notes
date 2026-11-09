// ex2-compaction — OSTEP 16.6 OS Support: external fragmentation 과 compaction (그림 16.6 과 같은 상황)
// 실행: cargo run
//
// 64KB 물리 메모리, 0~16KB 는 OS. 8KB 세그먼트 세 개가 띄엄띄엄 놓여 빈 공간 24KB 가 8KB 씩 세 조각이다.
// (OSTEP 그림 16.6 은 칸 배치를 그림으로만 보여 주므로, 같은 수치가 나오도록 배치를 정했다.)
// 20KB 세그먼트 요청은 실패한다 -> compaction 으로 세그먼트를 앞으로 모으고 base 를 고친 뒤 다시 요청한다.
// 단위는 모두 KB.
//
// Rust 18장 연결: for 루프의 구조체 해체, 클로저 매개변수 패턴(|&&(_, len)|),
// 슬라이스 패턴([only], [first, .., last]), match 의 Some(&(start, _)) 해체.

const MEM_START: u32 = 16; // OS 다음부터
const MEM_END: u32 = 64;

#[derive(Debug, Clone)]
struct Seg {
    name: &'static str,
    base: u32,
    size: u32,
}

/// 세그먼트 사이의 빈 구간 (시작, 길이). segs 는 base 순으로 정렬되어 있다고 가정한다.
fn holes(segs: &[Seg]) -> Vec<(u32, u32)> {
    let mut result = Vec::new();
    let mut cursor = MEM_START;
    for &Seg { base, size, .. } in segs {
        if base > cursor {
            result.push((cursor, base - cursor));
        }
        cursor = base + size;
    }
    if cursor < MEM_END {
        result.push((cursor, MEM_END - cursor));
    }
    result
}

fn describe(holes: &[(u32, u32)]) -> String {
    let total: u32 = holes.iter().map(|&(_, len)| len).sum();
    match holes {
        [] => String::from("no free space"),
        [(start, len)] => format!("1 hole: {}KB at {}KB (total {}KB)", len, start, total),
        [first, .., last] => format!(
            "{} holes, first at {}KB, last at {}KB, total {}KB, largest {}KB",
            holes.len(),
            first.0,
            last.0,
            total,
            holes.iter().map(|&(_, len)| len).max().unwrap_or(0)
        ),
    }
}

/// first fit 으로 빈 구간을 고른다. 없으면 None.
fn first_fit(holes: &[(u32, u32)], want: u32) -> Option<u32> {
    match holes.iter().find(|&&(_, len)| len >= want) {
        Some(&(start, _)) => Some(start),
        None => None,
    }
}

/// 세그먼트를 앞으로 모은다. 복사한 양(KB)을 돌려준다. 실제 OS 라면 이동한 프로세스를 멈추고
/// 데이터를 복사한 뒤 그 프로세스의 세그먼트 base 레지스터 값을 고쳐야 한다.
fn compact(segs: &mut [Seg]) -> u32 {
    let mut cursor = MEM_START;
    let mut copied = 0;
    for seg in segs.iter_mut() {
        if seg.base != cursor {
            println!("  move {}: base {}KB -> {}KB", seg.name, seg.base, cursor);
            copied += seg.size;
            seg.base = cursor;
        }
        cursor += seg.size;
    }
    copied
}

fn main() {
    let mut segs = vec![
        Seg { name: "A", base: 24, size: 8 },
        Seg { name: "B", base: 40, size: 8 },
        Seg { name: "C", base: 56, size: 8 },
    ];
    let want = 20;

    let h = holes(&segs);
    println!("before : {}", describe(&h));
    println!("alloc {}KB first fit -> {:?}", want, first_fit(&h, want));

    let copied = compact(&mut segs);
    let h = holes(&segs);
    println!("after compaction (copied {}KB): {}", copied, describe(&h));
    match first_fit(&h, want) {
        Some(base) => {
            segs.push(Seg { name: "D", base, size: want });
            println!("alloc {}KB first fit -> base {}KB", want, base);
        }
        None => println!("alloc {}KB still fails", want),
    }
    println!("final  : {}", describe(&holes(&segs)));
    for Seg { name, base, size } in &segs {
        println!("  {} [{}KB, {}KB)", name, base, base + size);
    }
}
