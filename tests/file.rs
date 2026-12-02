//! A `file` control, drawn and pressed headless, with a picker of its own.

use std::{cell::RefCell, rc::Rc, time::Duration};

use freya::prelude::*;
use freya_hypereffect::{ClientHost, FilePicker, HyperView, PickedFile, SharedHost};
use freya_testing::prelude::*;

const PAGE: &str = r#"element {"id":"receipt","type":"file","bind":"receipt","onChange":{"action":"check"}}
"#;

#[test]
fn picked_files_are_sent_then_shown() {
    let sent = Rc::new(RefCell::new(Vec::<String>::new()));
    let lines = sent.clone();
    let picker: FilePicker = Rc::new(|_| {
        Box::pin(async {
            Some(vec![PickedFile {
                name: "receipt.txt".into(),
                mime: "text/plain".into(),
                data: b"two coffees".to_vec(),
            }])
        })
    });
    let app = move || {
        let lines = lines.clone();
        let host: SharedHost = use_hook(move || {
            let mut host = ClientHost::new(move |line| lines.borrow_mut().push(line));
            host.receive(PAGE.as_bytes());
            Rc::new(RefCell::new(host)) as SharedHost
        });
        let rev = use_state(|| 0u64);
        HyperView::new(host, rev).file_picker(picker.clone())
    };
    let (mut runner, _) = TestingRunner::new(app, Size2D::new(600., 400.), |_| {}, 1.0);
    runner.poll(Duration::from_millis(16), Duration::from_millis(500));
    // the control's only button, at the top left
    runner.click_cursor((40., 15.));
    runner.poll(Duration::from_millis(16), Duration::from_millis(500));

    let sent = sent.borrow();
    let file = sent.iter().position(|line| line.starts_with("file "));
    let action = sent.iter().position(|line| line.starts_with("action "));
    assert!(
        matches!((file, action), (Some(file), Some(action)) if file < action),
        "the file did not go before the action: {sent:?}"
    );
    assert!(sent[action.unwrap()].contains("receipt.txt"));
}
