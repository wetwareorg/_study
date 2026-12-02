import json, os, subprocess, tempfile

src_dir = os.environ["JANEWAY_SRC"]
lib_rs = os.path.join(src_dir, "lib.rs")
if not os.path.isfile(lib_rs):
    raise FileNotFoundError(lib_rs)

RUST_CODE = r'''
use auth::SigningDomain;

fn main() {
    let domains = ["x".to_string(), "a".repeat(200)];
    let payloads: Vec<Vec<u8>> = vec![
        vec![],
        vec![0x00, 0xff, 0x80, 0x7f],
        (0..=255u8).collect(),
        vec![0x42; 500],
    ];
    for dom in &domains {
        let d = SigningDomain::new(dom.clone());
        for p in &payloads {
            let buf = d.signing_buffer(p);
            if !buf.ends_with(p) {
                println!("{{\"verdict\": \"fail\", \"witness\": \"domain len {}, payload len {}\"}}", dom.len(), p.len());
                return;
            }
        }
    }
    println!("{{\"verdict\": \"pass\", \"witness\": \"all 8 (domain, payload) pairs ended with payload\"}}");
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
