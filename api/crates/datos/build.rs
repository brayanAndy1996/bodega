fn main() {
    // `sqlx::migrate!` mete las migraciones en el binario: si cambian, se recompila.
    println!("cargo:rerun-if-changed=migrations");
}
