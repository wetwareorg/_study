import json, os, subprocess, tempfile

src_dir = os.environ["JANEWAY_SRC"]
lib_rs = os.path.join(src_dir, "lib.rs")
if not os.path.isfile(lib_rs):
    raise FileNotFoundError(lib_rs)

RUST_CODE = r'''
use auth::SigningDomain;
use std::panic;

fn main() {
    let long_s = "a".repeat(100_000);
    let cases: Vec<(&str, &str)> = vec![
        ("space", " "),
        ("whitespace", "\t\n\r "),
        ("nul", "\0"),
        ("emoji", "\u{1F980}"),
        ("slashes", "///challenge///"),
        ("long", &long_s),
    ];
    for (name, s) in cases {
        let s_owned = s.to_string();
        if panic::catch_unwind(move || SigningDomain::new(s_owned)).is_err() {
            println!("{{\"verdict\": \"fail\", \"witness\": \"{}\"}}", name);
            return;
        }
    }
    println!("{{\"verdict\": \"pass\", \"witness\": \"6 edge-case non-empty domains accepted\"}}");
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
