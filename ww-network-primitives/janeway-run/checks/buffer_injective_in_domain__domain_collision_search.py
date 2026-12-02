import json, os, subprocess, tempfile

src_dir = os.environ["JANEWAY_SRC"]
lib_rs = os.path.join(src_dir, "lib.rs")
if not os.path.isfile(lib_rs):
    raise FileNotFoundError(lib_rs)

RUST_CODE = r'''
use auth::SigningDomain;
use std::collections::HashMap;

fn main() {
    let domains: Vec<String> = vec![
        "a".into(),
        "aa".into(),
        "b".into(),
        "a/challenge".into(),
        "/a".into(),
        "\x01a".into(),
        "a".repeat(127),
        "a".repeat(128),
        "a".repeat(129),
        "a".repeat(300),
    ];
    let payload = b"shared-payload";
    let mut seen: HashMap<Vec<u8>, String> = HashMap::new();
    for dom in domains {
        let buf = SigningDomain::new(dom.clone()).signing_buffer(payload);
        if let Some(prev) = seen.get(&buf) {
            if prev != &dom {
                println!("{{\"verdict\": \"fail\", \"witness\": \"collision between {:?} and {:?}\"}}", prev, dom);
                return;
            }
        } else {
            seen.insert(buf, dom);
        }
    }
    println!("{{\"verdict\": \"pass\", \"witness\": \"10 distinct domains produced distinct buffers\"}}");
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
