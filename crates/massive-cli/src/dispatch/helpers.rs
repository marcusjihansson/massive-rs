//! Helper used by every dispatch function: print `Ok(v)` in the selected
//! output format, print `Err(e)` to stderr, and **return the `Result`** so
//! the caller can propagate the error and the process exit code can reflect
//! success vs. failure.
///
/// The output format is read from a thread-local set once in `main`, so
/// `print_result!(…)` needs no extra argument at the 153 call sites.
#[macro_export]
macro_rules! print_result {
    ($expr:expr) => {{
        match $expr {
            Ok(v) => {
                let fmt = $crate::output::current_format();
                $crate::output::print_value(&v, fmt);
                Ok(())
            }
            Err(e) => {
                eprintln!("Error: {e}");
                Err(e)
            }
        }
    }};
}
