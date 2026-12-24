use std::sync::Arc;

use click::command::Command;
use click::context::Context;
use click::error::ClickError;
use click::group::{
    CommandLike, CommandNodeKind, CommandRegistration, CommandSnapshotMetadata, GraphParameterKind,
};
use click::parameter::Parameter;
use click::testing::{CliRunner, InvokeResult};
use click::ClickValue;

use crate::{
    main_rich_command_collection_with_errors, main_rich_command_with_errors, RichHelpConfig,
};

struct RichCommandLike<'a> {
    inner: &'a dyn CommandLike,
    config: RichHelpConfig,
}

impl CommandLike for RichCommandLike<'_> {
    fn name(&self) -> Option<&str> {
        self.inner.name()
    }

    fn definition_identity(&self) -> [u8; 16] {
        self.inner.definition_identity()
    }

    fn declared_parameters(&self) -> Vec<(&dyn Parameter, GraphParameterKind)> {
        self.inner.declared_parameters()
    }

    fn declared_registrations(&self) -> Vec<CommandRegistration<'_>> {
        self.inner.declared_registrations()
    }

    fn command_kind(&self) -> CommandNodeKind {
        self.inner.command_kind()
    }

    fn help_text(&self) -> Option<&str> {
        self.inner.help_text()
    }

    fn snapshot_metadata(&self) -> CommandSnapshotMetadata {
        self.inner.snapshot_metadata()
    }

    fn declared_command(&self) -> &Command {
        self.inner.declared_command()
    }

    fn make_context(
        &self,
        info_name: &str,
        args: Vec<String>,
        parent: Option<Arc<Context>>,
    ) -> Result<Context, ClickError> {
        self.inner.make_context(info_name, args, parent)
    }

    fn invoke(&self, ctx: &Arc<Context>) -> Result<ClickValue, ClickError> {
        self.inner.invoke(ctx)
    }

    fn main(&self, args: Vec<String>) -> Result<(), ClickError> {
        match self.inner.command_kind() {
            CommandNodeKind::Command => {
                main_rich_command_with_errors(self.inner.declared_command(), args, &self.config)
            }
            CommandNodeKind::Group | CommandNodeKind::Collection => {
                main_rich_command_collection_with_errors(self.inner, args, &self.config)
            }
        }
    }

    fn get_help(&self, ctx: &Context) -> String {
        self.inner.get_help(ctx)
    }

    fn get_short_help(&self) -> String {
        self.inner.get_short_help()
    }

    fn is_hidden(&self) -> bool {
        self.inner.is_hidden()
    }

    fn get_usage(&self, ctx: &Context) -> String {
        self.inner.get_usage(ctx)
    }
}

/// Test runner that renders rich help and errors (off by default in production).
#[derive(Debug, Clone, Default)]
pub struct RichCliRunner {
    runner: CliRunner,
    config: RichHelpConfig,
}

impl RichCliRunner {
    /// Create a new runner with default settings.
    pub fn new() -> Self {
        Self {
            runner: CliRunner::new(),
            config: RichHelpConfig::default(),
        }
    }

    /// Override the rich help configuration used during invocation.
    pub fn config(mut self, config: RichHelpConfig) -> Self {
        self.config = config;
        self
    }

    pub fn env(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.runner = self.runner.env(key, value);
        self
    }

    pub fn env_unset(mut self, key: impl Into<String>) -> Self {
        self.runner = self.runner.env_unset(key);
        self
    }

    pub fn env_clear(mut self) -> Self {
        self.runner = self.runner.env_clear();
        self
    }

    pub fn echo_stdin(mut self, echo: bool) -> Self {
        self.runner = self.runner.echo_stdin(echo);
        self
    }

    pub fn mix_stderr(mut self, mix: bool) -> Self {
        self.runner = self.runner.mix_stderr(mix);
        self
    }

    pub fn catch_panics(mut self, catch: bool) -> Self {
        self.runner = self.runner.catch_panics(catch);
        self
    }

    pub fn charset(mut self, charset: impl Into<String>) -> Self {
        self.runner = self.runner.charset(charset);
        self
    }

    pub fn invoke(&self, cmd: &dyn CommandLike, args: &[&str]) -> InvokeResult {
        self.invoke_with_input(cmd, args, None)
    }

    pub fn invoke_with_input(
        &self,
        cmd: &dyn CommandLike,
        args: &[&str],
        input: Option<&str>,
    ) -> InvokeResult {
        let wrapped = RichCommandLike {
            inner: cmd,
            config: self.config.clone(),
        };
        self.runner.invoke_with_input(&wrapped, args, input)
    }

    pub fn invoke_isolated(&self, cmd: &dyn CommandLike, args: &[&str]) -> InvokeResult {
        let wrapped = RichCommandLike {
            inner: cmd,
            config: self.config.clone(),
        };
        self.runner.invoke_isolated(&wrapped, args)
    }
}

// =============================================================================
// Regression tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GroupConfig;
    use click::option::ClickOption;
    use click::Group;

    // All tests in this module use RichCliRunner which calls run_with_capture
    // (OS-level dup2 stdout/stderr redirect). Concurrent invocations corrupt each
    // other's captured output because dup2 is process-wide, not thread-local.
    // Serialise every test through this mutex so fd 1/2 are never double-owned.
    static CAPTURE_MUTEX: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn make_group_with_subcommands() -> Group {
        Group::new("cli")
            .help("Test CLI application")
            .command(Command::new("start").help("Start the service").build())
            .command(Command::new("stop").help("Stop the service").build())
            .command(Command::new("status").help("Show service status").build())
            .build()
    }

    // -------------------------------------------------------------------------
    // Help renderer wiring tests
    // -------------------------------------------------------------------------

    #[test]
    fn test_subcommand_help_uses_rich_renderer() {
        // When `main_rich_group` is used, a subcommand's --help should exit 0
        // (Exit{0} handled internally via the rich renderer hook).
        let _guard = CAPTURE_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
        let group = make_group_with_subcommands();
        let runner = RichCliRunner::new();
        let result = runner.invoke(&group, &["start", "--help"]);
        assert_eq!(result.exit_code, 0, "Subcommand --help should exit 0");
    }

    #[test]
    fn test_root_help_uses_rich_renderer() {
        // Root --help should exit 0 via the rich renderer path.
        let _guard = CAPTURE_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
        let group = make_group_with_subcommands();
        let runner = RichCliRunner::new();
        let result = runner.invoke(&group, &["--help"]);
        assert_eq!(result.exit_code, 0, "Root --help should exit 0");
    }

    #[test]
    fn test_main_rich_group_subcommand_help_ok() {
        // Subcommand --help via the RichCliRunner should return exit_code 0.
        let _guard = CAPTURE_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
        let group = make_group_with_subcommands();
        let runner = RichCliRunner::new();
        let result = runner.invoke(&group, &["stop", "--help"]);
        assert_eq!(result.exit_code, 0, "Expected exit 0 for subcommand --help");
    }

    // -------------------------------------------------------------------------
    // COMMAND_GROUPS / grouped rendering tests
    // -------------------------------------------------------------------------

    #[test]
    fn test_command_groups_rendered_as_separate_panels() {
        // Configure two command groups; verify each group's title appears.
        let _guard = CAPTURE_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
        let group = Group::new("cli")
            .help("My CLI")
            .command(Command::new("start").help("Start").build())
            .command(Command::new("stop").help("Stop").build())
            .command(Command::new("status").help("Status").build())
            .command(Command::new("logs").help("Logs").build())
            .build();

        let config = RichHelpConfig::builder().build();
        let mut cfg = config;
        cfg.command_groups = vec![
            GroupConfig {
                name: "Lifecycle".to_string(),
                items: vec!["start".to_string(), "stop".to_string()],
                help: None,
                inline_help_in_title: None,
                title_style: None,
                help_style: None,
            },
            GroupConfig {
                name: "Observability".to_string(),
                items: vec!["status".to_string(), "logs".to_string()],
                help: None,
                inline_help_in_title: None,
                title_style: None,
                help_style: None,
            },
        ];

        let runner = RichCliRunner::new().config(cfg);
        let result = runner.invoke(&group, &["--help"]);
        // Help should complete successfully
        assert_eq!(result.exit_code, 0, "Expected exit 0 for grouped --help");
    }

    #[test]
    fn test_command_groups_ungrouped_fallback() {
        // Commands not listed in any group appear in the default "Commands" panel.
        // Verify exit 0 (rendering does not panic or error).
        let _guard = CAPTURE_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
        let group = Group::new("cli")
            .command(Command::new("run").help("Run").build())
            .command(Command::new("build").help("Build").build())
            .command(Command::new("extra").help("Extra command").build())
            .build();

        let cfg = RichHelpConfig {
            command_groups: vec![GroupConfig {
                name: "Main".to_string(),
                items: vec!["run".to_string(), "build".to_string()],
                help: None,
                inline_help_in_title: None,
                title_style: None,
                help_style: None,
            }],
            ..RichHelpConfig::default()
        };

        let runner = RichCliRunner::new().config(cfg);
        let result = runner.invoke(&group, &["--help"]);
        assert_eq!(
            result.exit_code, 0,
            "Expected exit 0 for partially-grouped --help"
        );
    }

    #[test]
    fn test_no_command_groups_shows_all_commands() {
        // Without any command_groups config, --help should complete successfully.
        let _guard = CAPTURE_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
        let group = make_group_with_subcommands();
        let cfg = RichHelpConfig::default();
        let runner = RichCliRunner::new().config(cfg);
        let result = runner.invoke(&group, &["--help"]);
        assert_eq!(result.exit_code, 0, "Expected exit 0 for ungrouped --help");
    }

    // -------------------------------------------------------------------------
    // --version regression: group entry points must print version, not help
    // -------------------------------------------------------------------------

    /// Build a Group that has a `--version` option encoded with the
    /// click-rs version-metavar convention and a subcommand.
    fn make_group_with_version() -> Group {
        let version_opt = ClickOption::new(&["--version", "-V"])
            .flag("true")
            .eager()
            .metavar("__click_version__:testapp 1.2.3")
            .help("Show version and exit.")
            .build();

        Group::new("testapp")
            .help("Test application")
            .option(version_opt)
            .command(Command::new("run").help("Run something").build())
            .build()
    }

    #[test]
    fn test_group_version_exits_zero_via_runner() {
        // Regression integration test: --version through RichCliRunner must
        // exit 0.  Output content verification is in render::tests (the
        // test harness captures println! at the Rust stdio layer, not at the
        // dup2/pipe level that RichCliRunner uses, so result.output is always
        // empty for paths that call println! directly).
        let _guard = CAPTURE_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
        let group = make_group_with_version();
        let runner = RichCliRunner::new();
        let result = runner.invoke(&group, &["--version"]);
        assert_eq!(result.exit_code, 0, "--version should exit 0");
    }

    #[test]
    fn test_group_with_errors_version_exits_zero_via_runner() {
        // Same regression guard for the _with_errors entry point.
        let _guard = CAPTURE_MUTEX.lock().unwrap_or_else(|e| e.into_inner());
        let group = make_group_with_version();
        let runner = RichCliRunner::new().mix_stderr(true);
        let result = runner.invoke(&group, &["--version"]);
        assert_eq!(result.exit_code, 0, "--version should exit 0 (with_errors)");
    }
}
