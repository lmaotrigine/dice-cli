fn run_git(args: &[&str]) -> Option<String> {
    let Ok(output) = std::process::Command::new("git").args(args).output() else {
        return None;
    };
    let mut out = output.status.success().then_some(output.stdout)?;
    while out.last().copied() == Some(b'\n') {
        out.pop();
    }
    String::from_utf8(out).ok()
}

fn emit_rerun_if_changed() -> Option<()> {
    println!("cargo::rerun-if-env-changed=DICE_BUILD_GIT_HASH");
    let git_head = run_git(&["rev-parse", "--git-path", "HEAD"])?;
    let git_head = std::path::Path::new(&git_head);
    if git_head.exists() {
        println!("cargo::rerun-if-changed={}", git_head.display());
    }
    let git_head_ref = run_git(&["symbolic-ref", "-q", "HEAD"])?;
    let git_head_ref_path = run_git(&["rev-parse", "--git-path", &git_head_ref])?;
    let git_head_ref_path = std::path::Path::new(&git_head_ref_path);
    if git_head_ref_path.exists() {
        println!("cargo::rerun-if-changed={}", git_head_ref_path.display());
    }
    Some(())
}

fn set_git_hash() -> Option<()> {
    if let Ok(hash) = std::env::var("DICE_BUILD_GIT_HASH") {
        if hash == "skip" {
            println!("cargo::rustc-env=DICE_BUILD_GIT_HASH=");
        } else {
            println!("cargo::rustc-env=DICE_BUILD_GIT_HASH={hash}");
        }
        return Some(());
    }
    let hash = run_git(&["rev-parse", "--short", "HEAD"])?;
    println!("cargo::rustc-env=DICE_BUILD_GIT_HASH={hash}");
    Some(())
}

fn main() {
    emit_rerun_if_changed();
    if set_git_hash().is_none() {
        println!("cargo::warning=Could not determine git hash. Setting to `<unknown>`");
        println!("cargo::rustc-env=DICE_BUILD_GIT_HASH=<unknown>");
    }
}
