use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;

mod diag;

const PY_CARGO: &str = include_str!("../python-template/Cargo.toml.tmpl");
const PY_INDEX: &str = include_str!("../python-template/index.html");
const PY_LIB: &str = include_str!("../python-template/lib.rs");
const PY_DEFAULT_CSS: &str = include_str!("../python-template/default.css");

#[derive(Parser)]
#[command(
    name = "veloasm",
    about = "veloasm - a fine-grained reactive Rust to WASM SPA framework",
    long_about = "veloasm is a fine-grained reactive Rust to WASM SPA framework with a tiny wasm core.\n\
                  Use `veloasm new` to scaffold, `veloasm dev` to run the dev server, `veloasm build` for production.\n\
                  A `.px` file is compiled through the Python bridge and mounted by the same WASM client."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Args)]
struct PythonOptions {
    /// Python interpreter that has velo-pyjsx installed
    #[arg(long, value_name = "PYTHON")]
    python: Option<String>,

    /// Directory for the generated Veloasm viewer
    #[arg(long, value_name = "DIR")]
    out: Option<PathBuf>,

    /// Entry callable in the .px file
    #[arg(long, default_value = "App", value_name = "NAME")]
    entry: String,
}

#[derive(Subcommand)]
enum Commands {
    /// Scaffold a new veloasm app from the template
    New {
        /// Name of the new app (used as directory name under examples/)
        name: String,
    },
    /// Start the dev server (trunk serve --watch)
    Dev {
        /// Example name, project directory, or .px file
        name: Option<String>,

        #[command(flatten)]
        python: PythonOptions,
    },
    /// Build for production (trunk build --release)
    Build {
        /// Example name, project directory, or .px file
        name: Option<String>,

        #[command(flatten)]
        python: PythonOptions,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::New { name } => cmd_new(&name),
        Commands::Dev { name, python } => {
            if let Some(source) = resolve_python_source(name.as_deref())? {
                cmd_python_dev(&source, &python)
            } else {
                cmd_dev(name.as_deref())
            }
        }
        Commands::Build { name, python } => {
            if let Some(source) = resolve_python_source(name.as_deref())? {
                cmd_python_build(&source, &python)
            } else {
                cmd_build(name.as_deref())
            }
        }
    }
}

fn cmd_new(name: &str) -> Result<()> {
    // Validate name
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        anyhow::bail!(
            "Invalid name '{}': use only alphanumeric, dash, or underscore",
            name
        );
    }

    let workspace_root = workspace_root()?;
    let template_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("cli-template");
    let target_dir = workspace_root.join("examples").join(name);

    if target_dir.exists() {
        anyhow::bail!("{} already exists", target_dir.display());
    }

    // Copy template
    copy_dir_all(&template_dir, &target_dir)
        .with_context(|| format!("Failed to copy template to {}", target_dir.display()))?;

    // Patch Cargo.toml: replace template name with user-chosen name
    let cargo_toml = target_dir.join("Cargo.toml");
    let content = fs::read_to_string(&cargo_toml)?;
    let content = content.replace("cli-template", name);
    fs::write(&cargo_toml, content)?;

    // Patch lib.rs: replace the template's run_app call if needed
    let lib_rs = target_dir.join("src").join("lib.rs");
    if lib_rs.exists() {
        let content = fs::read_to_string(&lib_rs)?;
        let content = content.replace("cli-template", name);
        fs::write(&lib_rs, content)?;
    }

    println!(
        "  Created veloasm app '{}' at {}",
        name,
        target_dir.display()
    );
    println!("  Next steps:");
    println!("    cd examples/{}", name);
    println!("    veloasm dev");
    Ok(())
}

fn cmd_dev(name: Option<&str>) -> Result<()> {
    let dir = resolve_example_dir(name)?;
    let index = dir.join("index.html");
    if !index.exists() {
        anyhow::bail!(
            "No index.html found in {}. Are you in a veloasm project?",
            dir.display()
        );
    }

    println!("  Starting dev server for {}...", index.display());
    println!("  (Ctrl+C to stop)");
    serve_trunk(&dir, &index)
}

fn cmd_python_dev(source: &Path, options: &PythonOptions) -> Result<()> {
    let project = prepare_python_project(source, options)?;
    let index = project.join("index.html");
    println!("  Starting dev server for {}...", index.display());
    println!("  (Ctrl+C to stop)");
    serve_trunk(&project, &index)
}

fn serve_trunk(dir: &Path, index: &Path) -> Result<()> {
    // Pipe Trunk's stderr so rustc diagnostics can be parsed for the dev
    // overlay's full file:line:col panel (Trunk's own WebSocket only carries
    // a pipeline summary). Terminal output is echoed through untouched.
    // Run Trunk from the project directory: it resolves the target crate
    // relative to its working directory, not the index.html path.
    // NOTE: `--watch` takes a path value (it is not a bare flag), so the
    // project dir is passed explicitly - otherwise only index.html itself
    // would be watched and src/ edits would never rebuild.
    //
    // Colors: a piped stderr makes cargo/rustc go monochrome, so color is
    // forced back on (and the pump paints error headers itself as a backstop).
    // `NO_COLOR` in the environment disables both.
    let mut cmd = Command::new("trunk");
    cmd.arg("serve")
        .arg("--watch")
        .arg(dir)
        .arg(index)
        .current_dir(dir)
        .stderr(Stdio::piped());
    if std::env::var_os("NO_COLOR").is_none() {
        cmd.env("CARGO_TERM_COLOR", "always")
            .env("CLICOLOR_FORCE", "1");
    }
    let mut child = cmd
        .spawn()
        .with_context(|| "Failed to run trunk serve. Is trunk installed? (cargo install trunk)")?;

    let diags = diag::DiagState::new();
    match diag::serve(Arc::clone(&diags)) {
        Ok(()) => println!(
            "  Diagnostics sidecar at http://127.0.0.1:{}/_veloasm/diagnostics",
            diag::DIAG_PORT
        ),
        Err(e) => eprintln!(
            "  (diagnostics sidecar unavailable: {e}; overlay falls back to Trunk's summary)"
        ),
    }
    if let Some(stderr) = child.stderr.take() {
        diag::pump_trunk_stderr(stderr, diags);
    }

    let status = child
        .wait()
        .with_context(|| "Failed to wait on trunk serve")?;

    if !status.success() {
        anyhow::bail!("trunk serve exited with status {}", status);
    }
    Ok(())
}

fn cmd_build(name: Option<&str>) -> Result<()> {
    let dir = resolve_example_dir(name)?;
    let index = dir.join("index.html");
    if !index.exists() {
        anyhow::bail!(
            "No index.html found in {}. Are you in a veloasm project?",
            dir.display()
        );
    }

    println!("  Building {} for production...", index.display());
    build_trunk(&dir, &index)
}

fn cmd_python_build(source: &Path, options: &PythonOptions) -> Result<()> {
    let project = prepare_python_project(source, options)?;
    let index = project.join("index.html");
    println!("  Building {} for production...", index.display());
    build_trunk(&project, &index)?;
    println!(
        "  Build complete. Python view output in {}",
        project.join("dist").display()
    );
    Ok(())
}

fn build_trunk(dir: &Path, index: &Path) -> Result<()> {
    let status = Command::new("trunk")
        .arg("build")
        .arg(index)
        .arg("--release")
        .current_dir(dir)
        .status()
        .with_context(|| "Failed to run trunk build. Is trunk installed? (cargo install trunk)")?;

    if !status.success() {
        anyhow::bail!("trunk build exited with status {}", status);
    }

    println!("  Build complete. Output in {}", dir.join("dist").display());
    Ok(())
}

fn prepare_python_project(source: &Path, options: &PythonOptions) -> Result<PathBuf> {
    let project = python_project_dir(source, options.out.as_deref())?;
    fs::create_dir_all(project.join("public"))
        .with_context(|| format!("Failed to create {}", project.join("public").display()))?;
    fs::create_dir_all(project.join("src"))
        .with_context(|| format!("Failed to create {}", project.join("src").display()))?;

    let velo = workspace_root()?.join("crates").join("velo");
    if !velo.join("Cargo.toml").exists() {
        anyhow::bail!(
            "Cannot locate the veloasm crate at {}. Run this from the Veloasm checkout.",
            velo.display()
        );
    }

    let package = python_package_name(source);
    let velo_path = velo.to_string_lossy().replace('\\', "/");
    let cargo = PY_CARGO
        .replace("__PACKAGE__", &package)
        .replace("__VELO_PATH__", &velo_path);

    fs::write(project.join("Cargo.toml"), cargo)?;
    fs::write(project.join("index.html"), PY_INDEX)?;
    fs::write(project.join("src").join("lib.rs"), PY_LIB)?;
    fs::write(project.join("public").join("view.css"), python_css(source)?)?;

    build_python_view(source, &project, options)?;
    println!(
        "  Python view {} -> {}",
        source.display(),
        project.display()
    );
    Ok(project)
}

fn build_python_view(source: &Path, project: &Path, options: &PythonOptions) -> Result<()> {
    let python = options
        .python
        .clone()
        .or_else(|| {
            env::var("VELO_PYTHON")
                .ok()
                .filter(|value| !value.is_empty())
        })
        .unwrap_or_else(default_python);
    let output = project.join("public").join("view.json");

    println!(
        "  Python: {} -m velo_pyjsx build {}",
        python,
        source.display()
    );
    let status = Command::new(&python)
        .arg("-m")
        .arg("velo_pyjsx")
        .arg("build")
        .arg(source)
        .arg("--entry")
        .arg(&options.entry)
        .arg("--pretty")
        .arg("--check")
        .arg("--strict")
        .arg("-o")
        .arg(&output)
        .status()
        .with_context(|| {
            format!(
                "Failed to run `{python}`. Install velo-pyjsx with \
                 `{python} -m pip install -e integrations/pyjsx`, or pass --python."
            )
        })?;

    if !status.success() {
        anyhow::bail!(
            "Python view build failed. Is velo-pyjsx installed for `{python}`? \
             Try `{python} -m pip install -e integrations/pyjsx` or pass --python."
        );
    }
    Ok(())
}

fn python_project_dir(source: &Path, out: Option<&Path>) -> Result<PathBuf> {
    if let Some(out) = out {
        if out.is_absolute() {
            return Ok(out.to_path_buf());
        }
        return Ok(env::current_dir()
            .context("Failed to determine current directory")?
            .join(out));
    }

    let start = source
        .parent()
        .ok_or_else(|| anyhow::anyhow!("{} has no parent directory", source.display()))?;
    let root = find_workspace_root(start)
        .or_else(|| env::current_dir().ok())
        .context("Failed to determine the generated viewer directory")?;
    let stem = source
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("view");
    Ok(root.join("target").join("veloasm-python").join(stem))
}

fn python_css(source: &Path) -> Result<String> {
    let Some(dir) = source.parent() else {
        return Ok(PY_DEFAULT_CSS.to_string());
    };

    let mut candidates = vec![source.with_extension("css")];
    candidates.push(dir.join("view.css"));
    candidates.push(dir.join("style.css"));

    for path in candidates {
        if path.is_file() {
            return fs::read_to_string(&path)
                .with_context(|| format!("Failed to read {}", path.display()));
        }
    }
    Ok(PY_DEFAULT_CSS.to_string())
}

fn python_package_name(source: &Path) -> String {
    let stem = source
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("view");
    let mut slug = String::new();
    for ch in stem.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
        } else if !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let slug = slug.trim_matches('-');
    format!(
        "veloasm-python-{}",
        if slug.is_empty() { "view" } else { slug }
    )
}

fn default_python() -> String {
    if cfg!(windows) {
        "python".to_string()
    } else {
        "python3".to_string()
    }
}

fn resolve_python_source(name: Option<&str>) -> Result<Option<PathBuf>> {
    let cwd = env::current_dir().context("Failed to determine current directory")?;

    if let Some(name) = name {
        let candidate = cwd.join(name);
        if is_python_view(&candidate) {
            return Ok(Some(canonical_or_error(&candidate)?));
        }

        if is_python_view(Path::new(name)) {
            if let Ok(root) = workspace_root() {
                let in_examples = root.join("examples").join(name);
                if in_examples.is_file() {
                    return Ok(Some(canonical_or_error(&in_examples)?));
                }
            }
            anyhow::bail!("Python view not found: {}", candidate.display());
        }
        return Ok(None);
    }

    if cwd.join("index.html").exists() {
        return Ok(None);
    }

    let mut views = Vec::new();
    for entry in fs::read_dir(&cwd)? {
        let path = entry?.path();
        if is_python_view(&path) {
            views.push(path);
        }
    }
    match views.len() {
        0 => Ok(None),
        1 => Ok(Some(canonical_or_error(&views[0])?)),
        _ => {
            views.sort();
            let names = views
                .iter()
                .map(|path| path.display().to_string())
                .collect::<Vec<_>>()
                .join(", ");
            anyhow::bail!(
                "Multiple .px files found ({names}); pass one explicitly, e.g. `veloasm dev app.px`"
            )
        }
    }
}

fn canonical_or_error(path: &Path) -> Result<PathBuf> {
    path.canonicalize()
        .with_context(|| format!("Python view not found: {}", path.display()))
}

fn is_python_view(path: &Path) -> bool {
    path.extension()
        .and_then(|value| value.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("px"))
}

fn find_workspace_root(start: &Path) -> Option<PathBuf> {
    for dir in start.ancestors() {
        let manifest = dir.join("Cargo.toml");
        if let Ok(contents) = fs::read_to_string(&manifest) {
            if contents.lines().any(|line| line.trim() == "[workspace]") {
                return Some(dir.to_path_buf());
            }
        }
    }
    None
}

fn resolve_example_dir(name: Option<&str>) -> Result<PathBuf> {
    match name {
        Some(n) => Ok(workspace_root()?.join("examples").join(n)),
        None => std::env::current_dir().context("Failed to determine current directory"),
    }
}

fn workspace_root() -> Result<PathBuf> {
    // CARGO_MANIFEST_DIR for veloasm-cli is crates/velo-cli, so go up two levels.
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    Ok(manifest.parent().unwrap().parent().unwrap().to_path_buf())
}

fn copy_dir_all(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let dst_path = dst.join(entry.file_name());
        if file_type.is_dir() {
            copy_dir_all(&entry.path(), &dst_path)?;
        } else {
            fs::copy(&entry.path(), &dst_path)?;
        }
    }
    Ok(())
}
