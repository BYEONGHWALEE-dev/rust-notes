// OSTEP 14.2 malloc() / 14.3 free() / 14.4 Common Errors
// malloc·free를 사람이 짝 맞추는 대신, 소유자가 스코프를 벗어날 때 free가 한 번만 자동으로 불린다는 것을 출력으로 확인한다.
// 뒤 장 미리 보기: struct(5장), Drop 트레이트(15장). 여기서는 "값이 버려질 때 drop()이 자동 호출된다"만 알면 된다.
// 실행: cargo run

struct Block {
    name: String,
    data: Vec<u8>,
}

impl Block {
    fn new(name: &str, size: usize) -> Block {
        println!("  malloc({size}) -> {name}");
        Block {
            name: String::from(name),
            data: vec![0; size],
        }
    }
}

impl Drop for Block {
    fn drop(&mut self) {
        println!("  free({}) [{} bytes]", self.name, self.data.len());
    }
}

fn consume(b: Block) {
    println!("  consume: {} 의 소유권을 받음", b.name);
} // b가 여기서 drop된다: free 책임이 호출자에서 이 함수로 넘어왔기 때문

fn pass_through(b: Block) -> Block {
    println!("  pass_through: {} 를 받았다가 돌려줌", b.name);
    b
}

fn len_of(b: &Block) -> usize {
    b.data.len()
}

fn main() {
    println!("1) 스코프 끝 = free (Forgetting To Free 없음)");
    {
        let _a = Block::new("a", 16);
        println!("  ... a 사용 중");
    }

    println!("2) move 뒤 원래 변수는 무효 (Freeing Repeatedly 없음)");
    let b = Block::new("b", 32);
    consume(b);
    // consume(b); // E0382 use of moved value: 두 번째 free가 될 호출을 컴파일러가 막는다

    println!("3) 반환으로 소유권 돌려받기");
    let c = Block::new("c", 8);
    let c = pass_through(c);

    println!("4) 참조(&)는 free 책임이 없다: len = {}", len_of(&c));

    println!("5) 일찍 해제하려면 drop(값). 그 뒤 사용은 컴파일 에러 (dangling pointer 없음)");
    let d = Block::new("d", 4);
    drop(d);
    // println!("{}", d.name); // E0382 borrow of moved value: `d`

    println!("main 끝");
}
