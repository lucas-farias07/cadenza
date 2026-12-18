fn main() {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() == Some("--editor-spike") {
        cadenza_ui::spike::run(args.next());
    } else {
        cadenza_ui::run(Vec::new());
    }
}
