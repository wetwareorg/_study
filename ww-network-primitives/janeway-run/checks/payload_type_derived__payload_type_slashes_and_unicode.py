import json, os, subprocess, tempfile

src_dir = os.environ["JANEWAY_SRC"]
lib_rs = os.path.join(src_dir, "lib.rs")
if not os.path.isfile(lib_rs):
    raise FileNotFoundError(lib_rs)

RUST_CODE = r'''
use auth::SigningDomain;

fn main() {
    let cases = [
        "/already-slashed",
        "foo/challenge",
        "/",
        "\u{1F980}/test",
        "a\0b",
    ];
    for &c in &cases {
        let d = SigningDomain::new(c);
        let expected = format!("/{}/challenge", c);
        if d.payload_type() != expected.as_bytes() {
            println!("{{\"verdict\": \"fail\", \"witness\": \"mismatch for {:?}\"}}", c);
            return;
        }
    }
    println!("{{\"verdict\": \"pass\", \"witness\": \"5 edge domains matched /<domain>/challenge\"}}");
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
