fn main() {
    embuild::espidf::sysenv::output();
    // The one BYTE version (APP_VERSION_NAME in byte-mesh/mesh/update.py, e.g. "0.5"); BYTE_MESH=<path> or next to byte.
    let dir = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let mesh = std::env::var("BYTE_MESH").map(std::path::PathBuf::from).unwrap_or_else(|_| dir.join("../../byte-mesh"));
    let update = mesh.join("mesh/update.py");
    println!("cargo:rerun-if-changed={}", update.display());
    println!("cargo:rerun-if-env-changed=BYTE_MESH");
    let name = std::fs::read_to_string(&update).ok().and_then(|t| {
        t.lines().find_map(|l| l.strip_prefix("APP_VERSION_NAME").and_then(|r| r.split('"').nth(1)).map(str::to_string))
    });
    let name = name.unwrap_or_else(|| panic!("APP_VERSION_NAME not found in {} (set BYTE_MESH)", update.display()));
    println!("cargo:rustc-env=BYTE_VERSION={name}");
}
