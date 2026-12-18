fn main() {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("--editor-spike") => cadenza_ui::spike::run(args.next()),
        Some("--font-check") => cadenza_ui::fontcheck::run(),
        _ => cadenza_ui::run(Vec::new()),
    }
}
