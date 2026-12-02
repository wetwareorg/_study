import json, os, subprocess, tempfile

src_dir = os.environ["JANEWAY_SRC"]
lib_rs = os.path.join(src_dir, "lib.rs")
if not os.path.isfile(lib_rs):
    raise FileNotFoundError(lib_rs)

RUST_CODE = r'''
use auth::SigningDomain;

fn main() {
    let domains = vec![
        "a".to_string(),
        "\u{1F980}".to_string(),
        "\u{00E9}".repeat(63),
        "z".repeat(127),
    ];
    for dom in domains {
        let d = SigningDomain::new(dom.clone());
        let buf = d.signing_buffer(b"payload");
        if buf[0] as usize != dom.len() {
            println!("{{\"verdict\": \"fail\", \"witness\": \"byte_len {}, first_byte {}\"}}", dom.len(), buf[0]);
            return;
        }
    }
    println!("{{\"verdict\": \"pass\", \"witness\": \"lengths 1, 4, 126, 127 all matched first byte\"}}");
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
