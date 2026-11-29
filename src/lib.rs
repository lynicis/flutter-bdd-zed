use std::fs;

use zed::settings::LspSettings;
use zed_extension_api as zed;

/// Standalone Zed extension for Flutter projects that practice A-TDD with
/// `bdd_widget_test`. It provides the Gherkin language itself and runs the
/// native `flutter-bdd-lsp` binary (see `lsp/`).
struct FlutterBddExtension {
    did_find_server: bool,
}

const SERVER_ID: &str = "flutter-bdd";
/// Repo whose `flutter-bdd-lsp-v*` releases carry the prebuilt server binaries.
const RELEASE_REPO: &str = "lynicis/flutter-bdd-zed";

impl FlutterBddExtension {
    /// Downloads (once) and returns the prebuilt `flutter-bdd-lsp` binary for
    /// this platform, published as a gzip asset on the release repo.
    fn binary_path(&mut self, id: &zed::LanguageServerId) -> zed::Result<String> {
        let (os, arch) = zed::current_platform();
        let triple = match (os, arch) {
            (zed::Os::Mac, zed::Architecture::Aarch64) => "aarch64-apple-darwin",
            (zed::Os::Mac, zed::Architecture::X8664) => "x86_64-apple-darwin",
            (zed::Os::Linux, zed::Architecture::X8664) => "x86_64-unknown-linux-gnu",
            (zed::Os::Linux, zed::Architecture::Aarch64) => "aarch64-unknown-linux-gnu",
            (zed::Os::Windows, zed::Architecture::X8664) => "x86_64-pc-windows-msvc",
            _ => {
                return Err(format!(
                    "flutter-bdd-lsp does not support this platform ({os:?}, {arch:?})"
                ))
            }
        };

        // Windows only launches executables that carry the `.exe` suffix.
        let binary_name = if os == zed::Os::Windows {
            format!("flutter-bdd-lsp-{triple}.exe")
        } else {
            format!("flutter-bdd-lsp-{triple}")
        };
        let binary_exists = fs::metadata(&binary_name).is_ok_and(|stat| stat.is_file());
        if self.did_find_server && binary_exists {
            return Ok(binary_name);
        }

        zed::set_language_server_installation_status(
            id,
            &zed::LanguageServerInstallationStatus::CheckingForUpdate,
        );
        let release = match zed::latest_github_release(
            RELEASE_REPO,
            zed::GithubReleaseOptions {
                require_assets: true,
                pre_release: false,
            },
        ) {
            Ok(release) => release,
            Err(error) => {
                if binary_exists {
                    // GitHub unreachable, but a previously downloaded binary works.
                    self.did_find_server = true;
                    return Ok(binary_name);
                }
                return Err(error);
            }
        };

        let asset_name = format!("{binary_name}.gz");
        let asset = release
            .assets
            .iter()
            .find(|asset| asset.name == asset_name)
            .ok_or_else(|| {
                format!(
                    "release {} of {RELEASE_REPO} has no asset '{asset_name}'",
                    release.version
                )
            })?;

        zed::set_language_server_installation_status(
            id,
            &zed::LanguageServerInstallationStatus::Downloading,
        );
        zed::download_file(
            &asset.download_url,
            &binary_name,
            zed::DownloadedFileType::Gzip,
        )?;
        if os != zed::Os::Windows {
            zed::make_file_executable(&binary_name)?;
        }

        self.did_find_server = true;
        Ok(binary_name)
    }
}

impl zed::Extension for FlutterBddExtension {
    fn new() -> Self {
        Self {
            did_find_server: false,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<zed::Command> {
        // 1. Binary explicitly configured in settings
        //    (`lsp.flutter-bdd.binary.path`).
        if let Some(binary) = LspSettings::for_worktree(SERVER_ID, worktree)
            .ok()
            .and_then(|settings| settings.binary)
        {
            if let Some(path) = binary.path {
                return Ok(zed::Command {
                    command: path,
                    args: binary.arguments.unwrap_or_default(),
                    env: Default::default(),
                });
            }
        }

        // 2. Prebuilt binary downloaded from the release repo.
        Ok(zed::Command {
            command: self.binary_path(language_server_id)?,
            args: Vec::new(),
            env: Default::default(),
        })
    }

    fn language_server_workspace_configuration(
        &mut self,
        _language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<Option<zed::serde_json::Value>> {
        // The server requests the `bddWidgetTestHelper` configuration section,
        // so the value is that section's content.
        let settings = LspSettings::for_worktree(SERVER_ID, worktree)
            .ok()
            .and_then(|lsp_settings| lsp_settings.settings.clone())
            .unwrap_or_else(|| zed::serde_json::json!({}));
        Ok(Some(settings))
    }
}

zed::register_extension!(FlutterBddExtension);
