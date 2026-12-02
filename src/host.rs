use std::{cell::RefCell, rc::Rc};

use hypereffect::{
    Log, LogType, Map, Value as Json,
    client::{Client, PickedFile, ResolvedTree},
};
use serde::Serialize;

/// What a [`HyperView`](crate::HyperView) draws and talks to.
pub trait HyperHost {
    /// The resolved element tree, roots first.
    fn tree(&self) -> Vec<ResolvedTree>;

    /// The signal at `path`.
    fn value(&self, path: &str) -> Option<Json>;

    /// Write a signal, as the user editing a field does.
    fn write(&mut self, path: &str, value: Json);

    /// Run the handler of element `id` for `event` (`onPress`, `onChange`, ...), and send the
    /// action it makes, if any.
    fn act(&mut self, id: &str, event: &str);

    /// The user picked `files` in the `file` control `id` (none clears it): send their content,
    /// then the action of its `onChange`. Hosts without file controls can leave it doing
    /// nothing.
    fn pick_files(&mut self, id: &str, files: Vec<PickedFile>) {
        let _ = (id, files);
    }

    /// Counts the changes the host made on its own, signals included: a signal may change (a
    /// checkbox ticked from elsewhere) while the tree does not, and the view redraws when this
    /// number does. Hosts whose signals only change through the view can leave it at 0.
    fn revision(&self) -> u64 {
        0
    }

    /// Whether the session is over: the view keeps the last tree on screen, but the user cannot
    /// act on it. Hosts that never end a session can leave it at `false`.
    fn is_closed(&self) -> bool {
        false
    }

    /// What went wrong, to show above the interface.
    fn error(&self) -> Option<String> {
        None
    }

    /// The logs the view has not shown yet, oldest first. The view drains them and shows the
    /// levels it was asked to as toasts. [`ClientHost`] prints every log to the console as it
    /// arrives, before keeping it for the view.
    fn take_logs(&mut self) -> Vec<Log> {
        Vec::new()
    }
}

/// A host shared between the component that draws it and whatever feeds it.
pub type SharedHost = Rc<RefCell<dyn HyperHost>>;

/// A [`Client`] and the way to the server.
pub struct ClientHost {
    client: Client,
    send: Box<dyn FnMut(String)>,
    open: Box<dyn FnMut(String)>,
    diagnostic: Box<dyn FnMut(String)>,
    log: Box<dyn FnMut(&Log)>,
    logs: Vec<Log>,
    error: Option<String>,
}

impl ClientHost {
    /// `send` writes a line to the server. It is called with the `hello` first.
    pub fn new(send: impl FnMut(String) + 'static) -> Self {
        Self::with_hello(send, &Map::new())
    }

    /// Like [`ClientHost::new`], with `hello` as the object of the `hello` line. Its members
    /// mean nothing to hypereffect: the protocol on top of it gives them their meaning.
    pub fn with_hello<T: Serialize + ?Sized>(
        mut send: impl FnMut(String) + 'static,
        hello: &T,
    ) -> Self {
        let mut client = Client::new();
        send(client.hello_with(hello));
        Self {
            client,
            send: Box::new(send),
            open: Box::new(|_| {}),
            diagnostic: Box::new(|diagnostic| eprintln!("hypereffect: {diagnostic}")),
            log: Box::new(print_log),
            logs: Vec::new(),
            error: None,
        }
    }

    /// Decide what a button asking to open a URL does. Without this they do nothing: the host
    /// owns that decision (a server must not be able to start a payment this way).
    pub fn on_open(mut self, open: impl FnMut(String) + 'static) -> Self {
        self.open = Box::new(open);
        self
    }

    /// Decide where the server's mistakes go (a message it could not apply, an expression that
    /// failed). They are for whoever wrote the server, not the user: by default they are
    /// printed to stderr.
    pub fn on_diagnostic(mut self, diagnostic: impl FnMut(String) + 'static) -> Self {
        self.diagnostic = Box::new(diagnostic);
        self
    }

    /// Decide where the server's log messages go. By default they are printed to the console.
    /// The view shows those its levels allow as toasts; this only decides the console side.
    pub fn on_log(mut self, log: impl FnMut(&Log) + 'static) -> Self {
        self.log = Box::new(log);
        self
    }

    /// The underlying client, to register message handlers on or read its metadata.
    pub fn client(&mut self) -> &mut Client {
        &mut self.client
    }

    /// Bytes from the server.
    pub fn receive(&mut self, bytes: &[u8]) {
        self.client.receive(bytes);
        self.report();
    }

    /// The server went away: the interface stays, but says so.
    pub fn close(&mut self, reason: Option<String>) {
        self.client.close();
        self.error = reason;
    }

    fn report(&mut self) {
        for log in self.client.take_logs() {
            (self.log)(&log);
            self.logs.push(log);
        }
        for url in self.client.take_opens() {
            (self.open)(url);
        }
        // the server's mistakes: for its developer, not on screen
        for diagnostic in self.client.take_diagnostics() {
            (self.diagnostic)(diagnostic);
        }
        if let Some(close) = self.client.closed() {
            let reason = match close.reason.as_deref() {
                Some(reason) => format!("Disconnected: {reason}"),
                None => "Disconnected. The server closed the connection.".to_string(),
            };
            self.error = Some(reason);
        }
    }
}

impl HyperHost for ClientHost {
    fn tree(&self) -> Vec<ResolvedTree> {
        self.client.tree()
    }

    fn value(&self, path: &str) -> Option<Json> {
        self.client.value(path).cloned()
    }

    fn write(&mut self, path: &str, value: Json) {
        if self.client.is_connected() {
            self.client.write(path, value);
        }
    }

    fn act(&mut self, id: &str, event: &str) {
        if self.client.is_connected()
            && let Some(line) = self.client.trigger(id, event)
        {
            (self.send)(line);
        }
        self.report();
    }

    fn pick_files(&mut self, id: &str, files: Vec<PickedFile>) {
        for line in self.client.pick_files(id, files) {
            (self.send)(line);
        }
        self.report();
    }

    fn is_closed(&self) -> bool {
        !self.client.is_connected()
    }

    fn error(&self) -> Option<String> {
        self.error.clone()
    }

    fn take_logs(&mut self) -> Vec<Log> {
        std::mem::take(&mut self.logs)
    }
}

fn print_log(log: &Log) {
    let level = match log.kind {
        LogType::Warning => "warning",
        LogType::Error => "error",
        LogType::Success => "success",
        LogType::Info => "info",
        LogType::Debug => "debug",
    };
    match &log.detail {
        Some(detail) => println!("hypereffect [{level}] {}: {detail}", log.summary),
        None => println!("hypereffect [{level}] {}", log.summary),
    }
}

#[cfg(test)]
mod tests {
    use hypereffect::{RendererMessage, json};

    use super::*;

    #[test]
    fn hello_carries_an_object() {
        let sent = Rc::new(RefCell::new(Vec::new()));
        let log = sent.clone();
        let _host = ClientHost::with_hello(
            move |line| log.borrow_mut().push(line),
            &json!({"room": "abc", "n": 1}),
        );

        let sent = sent.borrow();
        assert_eq!(sent.len(), 1);
        let Ok(RendererMessage::Hello(body)) = RendererMessage::parse(sent[0].trim_end()) else {
            panic!("not a hello");
        };
        assert_eq!(body["room"], json!("abc"));
        assert_eq!(body["n"], json!(1));
    }

    #[test]
    fn diagnostics_are_reported() {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = seen.clone();
        let mut host = ClientHost::new(|_| {}).on_diagnostic(move |d| log.borrow_mut().push(d));
        host.receive(b"element {\"id\":\"x\",\"type\":\"nonsense\"}\n");
        assert!(!seen.borrow().is_empty());
    }

    #[test]
    fn logs_are_logged_and_kept_for_the_view() {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let logged = seen.clone();
        let mut host =
            ClientHost::new(|_| {}).on_log(move |log| logged.borrow_mut().push(log.clone()));

        host.receive(
            b"log {\"summary\":\"Saved\",\"detail\":\"3 files updated\",\"type\":\"success\"}\n",
        );
        host.receive(b"log {\"summary\":\"tick\",\"type\":\"debug\"}\n");

        let seen = seen.borrow();
        assert_eq!(seen.len(), 2);
        assert_eq!(seen[0].kind, LogType::Success);
        assert_eq!(seen[0].detail.as_deref(), Some("3 files updated"));
        assert_eq!(seen[1].kind, LogType::Debug);

        assert_eq!(host.take_logs().len(), 2);
        assert!(host.take_logs().is_empty());
    }

    #[test]
    fn picked_files_go_before_the_action() {
        let sent = Rc::new(RefCell::new(Vec::new()));
        let log = sent.clone();
        let mut host = ClientHost::new(move |line| log.borrow_mut().push(line));
        host.receive(
            b"element {\"id\":\"receipt\",\"type\":\"file\",\"bind\":\"receipt\",\"onChange\":{\"action\":\"check\"}}\n",
        );
        host.pick_files(
            "receipt",
            vec![PickedFile {
                name: "a.txt".into(),
                mime: "text/plain".into(),
                data: b"hello".to_vec(),
            }],
        );

        let sent = sent.borrow();
        assert_eq!(sent.len(), 3, "hello, the file, the action");
        assert!(sent[1].starts_with("file "));
        assert!(sent[2].starts_with("action "));
        let picked = host.value("receipt").unwrap();
        assert_eq!(picked[0]["name"], json!("a.txt"));
        assert_eq!(picked[0]["size"], json!(5));
    }

    #[test]
    fn server_close_is_reported_and_stops_writes() {
        let mut host = ClientHost::new(|_| {});
        host.receive(b"signal {\"count\":1}\n");
        host.receive(b"close {\"reason\":\"session_not_found\"}\n");

        assert!(host.is_closed());
        assert_eq!(
            host.error().as_deref(),
            Some("Disconnected: session_not_found")
        );

        host.write("count", json!(2));
        assert_eq!(host.value("count"), Some(json!(1)));
    }
}
