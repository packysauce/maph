//! The GPU contract, checked without a GPU: naga parses and validates the emitted WGSL.

/// Parse and validate one module. The error is the parser's own, with the source line.
pub fn validate(source: &str) -> Result<(), String> {
    let module =
        naga::front::wgsl::parse_str(source).map_err(|error| error.emit_to_string(source))?;
    let mut validator = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    );
    validator
        .validate(&module)
        .map(|_| ())
        .map_err(|error| format!("{error:?}"))
}
