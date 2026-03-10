use pyo3_stub_gen::Result;

/// Generate the Python interface file (`.pyi`) using `pyo3-stub-gen`.
fn main() -> Result<()> {
    let stub = topologiq::stub_info()?;
    stub.generate()?;
    Ok(())
}
