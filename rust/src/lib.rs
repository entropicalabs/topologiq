use pyo3::prelude::*;

mod beams;

/// Root module exported to Python.
/// This is the module that will be imported as `topologiq._topologiq`.
#[pymodule]
mod _topologiq {
    #[pymodule_export]
    use crate::beams::check_critical_beams;
}

// Define the stub info gatherer function, which will be used by `pyo3-stub-gen`
// to generate the `.pyi` Python interface file from the `stub_gen` bin.
pyo3_stub_gen::define_stub_info_gatherer!(stub_info);
