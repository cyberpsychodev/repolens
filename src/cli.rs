fn main() -> Result<(), String> {
    if repolens::compare::cli()? {
        return Ok(());
    }
    let path = std::env::args_os()
        .nth(1)
        .ok_or("Usage: repolens-cli Cargo.lock > graph.dot")?;
    let g = repolens::Graph::parse(&std::fs::read_to_string(path).map_err(|e| e.to_string())?)?;
    if g.unresolved > 0 {
        eprintln!("{} unresolved edges", g.unresolved)
    }
    print!("{}", g.dot());
    Ok(())
}
