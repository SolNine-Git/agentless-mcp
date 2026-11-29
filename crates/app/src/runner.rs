//! The child-process port: the one way a linter run starts a process.

/// Starts a child process and waits for its outcome: the port that every linter run goes through.
pub trait ChildRunner: Send + Sync {
    /// Runs `spec` once.
    fn run(&self, spec: &io::Spec) -> io::Outcome;
}

/// The runner that starts a real child process with [`io::run`].
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemRunner;

impl ChildRunner for SystemRunner {
    fn run(&self, spec: &io::Spec) -> io::Outcome {
        io::run(spec)
    }
}
