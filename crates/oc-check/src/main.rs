use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let roots: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    let roots = if roots.is_empty() { vec![PathBuf::from(".")] } else { roots };
    let mut failing = 0;
    for root in &roots {
        let accepted = match oc_check::load_accepted(root) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("oc-check: {}: {e}", root.display());
                return ExitCode::FAILURE;
            }
        };
        for (path, f) in oc_check::check_tree(root) {
            let note = if accepted.contains(f.id) { "note: " } else { "" };
            println!("{note}{}:{}: {} {}: {}", path.display(), f.line, f.id, f.rule, f.message);
            failing += usize::from(note.is_empty());
        }
    }
    if failing == 0 {
        ExitCode::SUCCESS
    } else {
        eprintln!("oc-check: {failing} finding(s)");
        ExitCode::FAILURE
    }
}
