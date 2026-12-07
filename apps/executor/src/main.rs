fn main() -> Result<(), Box<dyn std::error::Error>> {
    let result = forest_runtime::engine_smoke_check()?;
    println!("Forest executor foundation: QuickJS smoke result = {result}");
    Ok(())
}
