//! Player-script execution boundary.
//!
//! This foundation checks that the embedded engine is available. It does not
//! accept player programs, expose host capabilities, or implement a sandbox.

/// Evaluate a fixed, trusted expression to verify the QuickJS dependency.
pub fn engine_smoke_check() -> Result<i32, rquickjs::Error> {
    let runtime = rquickjs::Runtime::new()?;
    let context = rquickjs::Context::full(&runtime)?;
    context.with(|ctx| ctx.eval("1 + 1"))
}
