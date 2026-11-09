// OSTEP 39.6 Writing Immediately with fsync(), 39.7 Renaming Files
// "임시 파일에 쓰기 → sync_all(fsync) → rename → 디렉토리 sync"로 파일을 원자적으로 교체한다.
// C 대응 예제: ../c/atomic_save.c
// 실행: cargo run   (Unix 전용: 디렉토리를 File::open해서 sync_all하는 부분과 MetadataExt)
//
// 왜 이 순서인가:
//   - 원본을 O_TRUNC로 열어 덮어쓰면, 쓰는 도중 크래시가 나면 반쯤 쓴 파일만 남는다.
//   - rename(2)은 같은 파일 시스템 안에서 원자적이라, 이름은 "옛 파일" 아니면 "새 파일"을 가리킨다.
//   - 하지만 rename 전에 sync_all을 안 하면, 이름은 새 파일로 바뀌었는데 데이터는 아직 디스크에 없을 수 있다.
//   - rename 자체(디렉토리 항목 변경)를 디스크에 남기려면 디렉토리도 sync한다.
// 참고: macOS에서 Rust의 sync_all은 fsync 대신 fcntl(F_FULLFSYNC)를 써서 디스크 캐시까지 비운다.

use std::fs::{self, File};
use std::io::{self, Write};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

fn tmp_path_for(path: &Path) -> io::Result<PathBuf> {
    let name = match path.file_name() {
        Some(n) => n,
        None => {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "path has no file name"));
        }
    };
    let mut tmp_name = name.to_os_string();
    tmp_name.push(".tmp");
    // 임시 파일은 반드시 같은 디렉토리(= 같은 파일 시스템)에 둔다. 다른 파일 시스템이면 rename이 EXDEV로 실패한다
    Ok(path.with_file_name(tmp_name))
}

fn write_tmp(tmp: &Path, data: &[u8]) -> io::Result<()> {
    let mut f = File::create(tmp)?;
    f.write_all(data)?;
    f.sync_all()?;
    Ok(())
} // 여기서 close

pub fn atomic_write(path: &Path, data: &[u8]) -> io::Result<()> {
    let tmp = tmp_path_for(path)?;
    if let Err(e) = write_tmp(&tmp, data) {
        // 원래 에러가 호출자에게 더 중요하므로 그것을 돌려준다. 정리 실패는 따로 알린다.
        if let Err(cleanup) = fs::remove_file(&tmp) {
            eprintln!("atomic_write: could not remove {}: {cleanup}", tmp.display());
        }
        return Err(e);
    }
    fs::rename(&tmp, path)?;

    let dir = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    File::open(dir)?.sync_all()?;
    Ok(())
}

fn show(path: &Path) -> io::Result<()> {
    let ino = fs::metadata(path)?.ino();
    let content = fs::read_to_string(path)?;
    println!("{}: ino={ino} content={content:?}", path.display());
    Ok(())
}

fn main() -> io::Result<()> {
    let path = Path::new("as_config.txt");
    atomic_write(path, b"version=1\n")?;
    show(path)?;
    atomic_write(path, b"version=2\n")?;
    show(path)?; // inode 번호가 바뀐다: 새 파일이 이름을 넘겨받았다

    let tmp = tmp_path_for(path)?;
    println!("tmp left? {}", tmp.exists());

    // 크래시 흉내: 임시 파일까지만 쓰고 rename 전에 프로세스가 죽었다고 하자
    write_tmp(&tmp, b"version=3 (half")?;
    println!("after crash before rename: {:?}", fs::read_to_string(path)?);
    fs::remove_file(&tmp)?;
    fs::remove_file(path)?;
    Ok(())
}
