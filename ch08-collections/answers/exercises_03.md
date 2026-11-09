# 책 과제 03 모범 답안 — 부서별 직원 관리 텍스트 인터페이스

> 검증: 미실행 (Rust 미설치 상태에서 작성. `cd exercises/03_employee_directory && cargo run`으로 확인할 것)

## 코드

```rust
use std::collections::HashMap;
use std::io;

fn main() {
    let mut company: HashMap<String, Vec<String>> = HashMap::new();
    println!("명령: Add <이름> to <부서> | List <부서> | List all | Quit");

    loop {
        let mut line = String::new();
        let bytes = io::stdin()
            .read_line(&mut line)
            .expect("입력을 읽지 못했습니다");
        // read_line은 EOF(Ctrl-D, 파이프 입력 끝)에서 0을 돌려준다. 없으면 무한 루프가 된다.
        if bytes == 0 {
            break;
        }

        let words: Vec<&str> = line.split_whitespace().collect();
        if words.is_empty() {
            continue;
        }

        if words[0] == "Quit" {
            break;
        } else if words.len() == 4 && words[0] == "Add" && words[2] == "to" {
            let name = words[1].to_string();
            let dept = words[3].to_string();
            println!("{}을(를) {}에 추가했습니다", name, dept);
            company.entry(dept).or_insert(Vec::new()).push(name);
        } else if words.len() == 2 && words[0] == "List" && words[1] == "all" {
            list_all(&company);
        } else if words.len() == 2 && words[0] == "List" {
            list_department(&company, words[1]);
        } else {
            println!("알 수 없는 명령: {}", line.trim());
        }
    }
}

fn list_department(company: &HashMap<String, Vec<String>>, dept: &str) {
    match company.get(dept) {
        Some(names) => {
            let mut sorted = names.clone();
            sorted.sort();
            for name in &sorted {
                println!("  {}", name);
            }
        }
        None => println!("{} 부서가 없습니다", dept),
    }
}

fn list_all(company: &HashMap<String, Vec<String>>) {
    // HashMap 순회 순서는 정해져 있지 않으므로 부서 이름을 정렬한 뒤 출력한다.
    let mut depts: Vec<&String> = company.keys().collect();
    depts.sort();
    for dept in depts {
        println!("{}:", dept);
        list_department(company, dept);
    }
}
```

## 예상 실행 예

```
명령: Add <이름> to <부서> | List <부서> | List all | Quit
Add Sally to Engineering
Sally을(를) Engineering에 추가했습니다
Add Amir to Sales
Amir을(를) Sales에 추가했습니다
Add Bob to Engineering
Bob을(를) Engineering에 추가했습니다
List Engineering
  Bob
  Sally
List all
Engineering:
  Bob
  Sally
Sales:
  Amir
Hello
알 수 없는 명령: Hello
Quit
```

## 포인트

- `HashMap<String, Vec<String>>`: 키는 부서, 값은 직원 벡터. `entry(dept).or_insert(Vec::new())`가 "없으면 빈 벡터를 만들고, 있든 없든 그 벡터의 `&mut`를 돌려준다"(8.3절).
- `println!`을 `entry(...)` *앞에* 둔 이유: `entry(dept)`와 `push(name)`이 `dept`, `name`의 소유권을 가져간다. 뒤에 출력하면 E0382(이동된 값 사용)가 난다.
- `company.get(dept)`에 `&str`을 넘길 수 있는 것은 `String` 키를 `&str`로 조회할 수 있기 때문이다.
- 출력 순서를 고정하려면 부서 키와 이름 목록을 *둘 다* 정렬해야 한다. 이름은 `Vec`에 넣은 순서가 유지되지만 알파벳 순은 아니다.
- `words`는 `line`을 빌린다. 둘 다 루프 한 바퀴 안에서 만들고 버리므로 대여 문제가 없다.
- 한계와 확장 아이디어: 이름이나 부서에 공백이 있으면 안 된다(`Add Mary Jane to Sales`). 같은 이름을 두 번 추가하면 중복된다. 부서 이름이 `all`이면 `List all`과 겹친다. `Remove` 명령, 대소문자 무시 등을 추가해 보자.

## 내 풀이 기록
- 내 예측:
- 실제 결과:
- 왜 달랐나:
