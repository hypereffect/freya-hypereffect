//! What text and controls are drawn with: monospaced code, and a skin of the app's own.

use std::{cell::RefCell, rc::Rc, time::Duration};

use freya::prelude::*;
use freya_hypereffect::{
    BadgeProps, ClientHost, FieldProps, HyperView, MONOSPACE, SelectProps, SharedHost, SharedSkin,
    Skin, TextProps, TextVariant,
};
use freya_testing::prelude::*;

const PAGE: &str = r#"element {"id":"code","type":"text","variant":"code","text":"let x = 1;"}
element {"id":"body","type":"text","text":"plain words"}
element {"id":"badge","type":"badge","variant":"success","text":"paid"}
element {"id":"pick","type":"select","label":"Size","bind":"size","options":[{"value":"s","label":"Small"},{"value":"l","label":"Large"}]}
signal {"size":"l"}
"#;

/// Runs a view of `PAGE`, with `skin` if one is given.
fn runner(skin: Option<SharedSkin>) -> TestingRunner {
    let app = move || {
        let host: SharedHost = use_hook(|| {
            let mut host = ClientHost::new(|_| {});
            host.receive(PAGE.as_bytes());
            Rc::new(RefCell::new(host)) as SharedHost
        });
        let rev = use_state(|| 0u64);
        let view = HyperView::new(host, rev);
        match skin.clone() {
            Some(skin) => view.skin(skin),
            None => view,
        }
    };
    let (mut runner, _) = TestingRunner::new(app, Size2D::new(600., 600.), |_| {}, 1.0);
    runner.poll(Duration::from_millis(16), Duration::from_millis(200));
    runner
}

/// The font families of the text that says `text`, if something says it.
fn families(runner: &TestingRunner, text: &str) -> Option<Vec<String>> {
    runner.find(|_, element| {
        if let Some(label) = Label::try_downcast(element)
            && label.text == text
        {
            return Some(Vec::new());
        }
        let paragraph = Paragraph::try_downcast(element)?;
        let said: String = paragraph.spans.iter().map(|s| s.text.as_ref()).collect();
        (said == text).then(|| {
            paragraph
                .text_style_data
                .font_families
                .iter()
                .map(|f| f.to_string())
                .collect()
        })
    })
}

#[test]
fn code_is_monospaced() {
    let runner = runner(None);
    let code = families(&runner, "let x = 1;").expect("the code is drawn");
    assert_eq!(code, vec![MONOSPACE.to_string()]);
    let body = families(&runner, "plain words").expect("the body text is drawn");
    assert!(!body.contains(&MONOSPACE.to_string()));
}

/// Writes everything it draws in capitals, and keeps what it was asked to draw.
#[derive(Default)]
struct Shouting {
    selects: RefCell<Vec<Option<String>>>,
}

impl Skin for Shouting {
    fn text(&self, props: TextProps) -> Element {
        let prefix = if props.variant == TextVariant::Code {
            "CODE "
        } else {
            ""
        };
        label()
            .text(format!("{prefix}{}", props.text.to_uppercase()))
            .into_element()
    }

    fn badge(&self, props: BadgeProps) -> Element {
        label()
            .text(format!("[{}]", props.text.to_uppercase()))
            .into_element()
    }

    fn select(&self, props: SelectProps) -> Element {
        self.selects.borrow_mut().push(props.selected.clone());
        let labels: Vec<String> = props.options.iter().map(|o| o.label.clone()).collect();
        label().text(labels.join("/")).into_element()
    }

    fn field(&self, props: FieldProps) -> Element {
        rect()
            .child(label().text(format!("{}:", props.label.unwrap_or_default())))
            .child(props.control)
            .into_element()
    }
}

#[test]
fn a_skin_draws_what_it_overrides() {
    let skin = Rc::new(Shouting::default());
    let runner = runner(Some(skin.clone() as SharedSkin));
    for said in [
        "CODE LET X = 1;",
        "PLAIN WORDS",
        "[PAID]",
        "Size:",
        "Small/Large",
    ] {
        assert!(families(&runner, said).is_some(), "nothing says {said:?}");
    }
    // the view tells the skin what is chosen
    assert_eq!(skin.selects.borrow().last(), Some(&Some("l".to_string())));
}
