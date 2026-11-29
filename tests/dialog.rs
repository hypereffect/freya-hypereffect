//! A dialog, drawn and pressed headless.

use std::{cell::RefCell, rc::Rc, time::Duration};

use freya::prelude::*;
use freya_hypereffect::{ClientHost, HyperView, SharedHost};
use freya_testing::prelude::*;

const PAGE: &str = r#"element {"id":"d","type":"dialog","title":"Hi","onDismiss":{"action":"close"}}
element {"id":"t","type":"text","parent":"d","text":"hello"}
"#;

#[test]
fn a_press_outside_a_dialog_dismisses_it() {
    let sent = Rc::new(RefCell::new(Vec::<String>::new()));
    let lines = sent.clone();
    let app = move || {
        let lines = lines.clone();
        let host: SharedHost = use_hook(move || {
            let mut host = ClientHost::new(move |line| lines.borrow_mut().push(line));
            host.receive(PAGE.as_bytes());
            Rc::new(RefCell::new(host)) as SharedHost
        });
        let rev = use_state(|| 0u64);
        HyperView::new(host, rev)
    };
    let (mut runner, _) = TestingRunner::new(app, Size2D::new(900., 700.), |_| {}, 1.0);
    runner.poll(Duration::from_millis(16), Duration::from_millis(500));
    let before = sent.borrow().len();
    runner.click_cursor((20., 680.));
    runner.poll(Duration::from_millis(16), Duration::from_millis(300));
    let after: Vec<String> = sent.borrow()[before..].to_vec();
    assert!(
        after.iter().any(|line| line.contains("close")),
        "nothing dismissed it: {after:?}"
    );
}
