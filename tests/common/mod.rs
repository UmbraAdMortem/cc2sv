use gag::BufferRedirect;
use std::io::Read;

pub(crate) fn args(args: &[&str]) -> Vec<String> {
    args.iter().map(|s| s.to_string()).collect()
}

pub(crate) fn redirect_stdout() -> BufferRedirect {
    BufferRedirect::stdout().unwrap()
}

pub(crate) fn redirect_stderr() -> BufferRedirect {
    BufferRedirect::stderr().unwrap()
}

pub(crate) fn read_drop_buffer(stream: BufferRedirect) -> String {
    let mut out = String::new();
    let _ = stream.into_inner().read_to_string(&mut out);
    return out;
}
