import json, os, subprocess, tempfile

src_dir = os.environ["JANEWAY_SRC"]
lib_rs = os.path.join(src_dir, "lib.rs")
if not os.path.isfile(lib_rs):
    raise FileNotFoundError(lib_rs)

RUST_CODE = r'''
use auth::SigningDomain;
use std::collections::HashMap;

fn main() {
    let d = SigningDomain::new("test-domain");
    let mut payloads: Vec<Vec<u8>> = vec![
        vec![],
        vec![0],
        vec![0, 0],
        vec![1],
        vec![0x80],
        vec![b'a'; 127],
        vec![b'a'; 128],
        vec![b'a'; 255],
        vec![b'a'; 256],
    ];
    let mut state: u64 = 123456789;
    for i in 0..100 {
        let len = (i % 40) as usize;
        let mut p = Vec::with_capacity(len);
        for _ in 0..len {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            p.push((state >> 33) as u8);
        }
        payloads.push(p);
    }
    let mut seen: HashMap<Vec<u8>, Vec<u8>> = HashMap::new();
    for p in payloads {
        let buf = d.signing_buffer(&p);
        if let Some(prev) = seen.get(&buf) {
            if prev != &p {
                println!("{{\"verdict\": \"fail\", \"witness\": \"collision between len {} and len {}\"}}", prev.len(), p.len());
                return;
            }
        } else {
            seen.insert(buf, p);
        }
    }
    println!("{{\"verdict\": \"pass\", \"witness\": \"109 payloads all produced distinct buffers\"}}");
}
'''

with tempfile.TemporaryDirectory() as tmp:
    rlib = os.path.join(tmp, "libauth.rlib")
    driver_rs = os.path.join(tmp, "driver.rs")
    driver_bin = os.path.join(tmp, "driver")
    subprocess.run(["rustc", "--edition", "2021", "--crate-type", "lib", "--crate-name", "auth", "-o", rlib, lib_rs], check=True)
    with open(driver_rs, "w") as f:
        f.write(RUST_CODE)
    subprocess.run(["rustc", "--edition", "2021", "--extern", f"auth={rlib}", "-o", driver_bin, driver_rs], check=True)
    res = subprocess.run([driver_bin], capture_output=True, text=True, check=True)
    print(res.stdout.strip().splitlines()[-1])
