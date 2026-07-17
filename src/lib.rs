use zed_extension_api::{self as zed, Command, LanguageServerId, Result, Worktree};

struct AxamlLspExtension;

impl zed::Extension for AxamlLspExtension {
    fn new() -> Self {
        AxamlLspExtension
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<Command> {
        let path = worktree.which("axsg-lsp").ok_or_else(|| {
            "axsg-lsp not found in PATH. Make sure `~/.dotnet/tools` is added to PATH \
             and `dotnet tool install --global XamlToCSharpGenerator.LanguageServer.Tool` executed."
                .to_string()
        })?;

        Ok(Command {
            command: path,
            args: vec![],
            env: worktree.shell_env(),
        })
    }
}

zed::register_extension!(AxamlLspExtension);
