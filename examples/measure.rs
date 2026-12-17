fn main() -> nietslov::Result<()> {
    println!("{}", nietslov::experiments::depth()?);
    println!("{}", nietslov::experiments::reuse()?);
    Ok(())
}
