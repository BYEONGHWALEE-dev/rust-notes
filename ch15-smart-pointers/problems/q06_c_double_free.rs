// 문제 q06 — 유형: C 대응 | 난이도: ★★★ | 관련 절: 15.4 Rc<T>, 참조 카운트 스마트 포인터
// 실행: rustc --edition 2021 q06_c_double_free.rs && ./q06_c_double_free
// 질문: (1) 아래 C 코드를 실행하면 어떤 버그가 생기는가? 몇 번째 free에서 무슨 일이 일어나는가?
//       (2) Rust 코드의 출력을 순서대로 적어 보라.
//       (3) Owner의 `buf` 필드를 `Rc<Buffer>` 대신 `Box<Buffer>`로 바꾸고,
//           같은 `Box` 하나를 o1과 o2에 모두 넣으려 하면 어떻게 되는가? (에러 코드까지)
//
// ---- 같은 일을 하는 C 코드 ----
// typedef struct { char *data; } Buffer;
// typedef struct { const char *label; Buffer *buf; } Owner;
//
// void owner_destroy(Owner *o) {
//     printf("drop owner %s\n", o->label);
//     free(o->buf->data);
//     free(o->buf);
// }
//
// int main(void) {
//     Buffer *buf = malloc(sizeof(Buffer));
//     buf->data = malloc(16);
//     Owner o1 = { "o1", buf };
//     Owner o2 = { "o2", buf };
//     owner_destroy(&o2);
//     owner_destroy(&o1);
//     return 0;
// }
// ------------------------------

use std::rc::Rc;

struct Buffer {
    name: &'static str,
}

impl Drop for Buffer {
    fn drop(&mut self) {
        println!("free {}", self.name);
    }
}

struct Owner {
    label: &'static str,
    buf: Rc<Buffer>,
}

impl Drop for Owner {
    fn drop(&mut self) {
        println!(
            "drop owner {} (strong = {})",
            self.label,
            Rc::strong_count(&self.buf)
        );
    }
}

fn main() {
    let buf = Rc::new(Buffer { name: "shared" });
    let o1 = Owner {
        label: "o1",
        buf: Rc::clone(&buf),
    };
    let o2 = Owner {
        label: "o2",
        buf: Rc::clone(&buf),
    };
    drop(buf);
    println!("main ends");
}
