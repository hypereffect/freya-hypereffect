//! Picking files for `file` controls: what a control asks for, and the system dialog that asks
//! the user on desktops.

use std::{future::Future, pin::Pin, rc::Rc};

pub use hypereffect::client::PickedFile;

/// What a `file` control asks the user for.
#[derive(Clone, Debug, PartialEq)]
pub struct FileRequest {
    /// The control's label, for the picker's title.
    pub title: Option<String>,
    /// Its `accept`, as in HTML: comma-separated media types (`image/png`, `image/*`) and
    /// extensions (`.pdf`). A hint: the server checks what it gets.
    pub accept: Option<String>,
    /// Whether several files can be picked at once.
    pub multiple: bool,
}

/// Asks the user for the files of a [`FileRequest`]: `None` if they cancel.
pub type FilePicker =
    Rc<dyn Fn(FileRequest) -> Pin<Box<dyn Future<Output = Option<Vec<PickedFile>>>>>>;

/// The system's file dialog, where there is one: none on Android, whose apps bring their own
/// picker (see [`HyperView::file_picker`](crate::HyperView::file_picker)).
#[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
pub(crate) fn system_picker() -> Option<FilePicker> {
    Some(Rc::new(|request: FileRequest| {
        Box::pin(async move {
            let mut dialog = rfd::AsyncFileDialog::new();
            if let Some(title) = &request.title {
                dialog = dialog.set_title(title);
            }
            if let Some(extensions) = extensions(request.accept.as_deref()) {
                dialog = dialog.add_filter("Accepted files", &extensions);
            }
            let handles = if request.multiple {
                dialog.pick_files().await?
            } else {
                vec![dialog.pick_file().await?]
            };
            let mut files = Vec::with_capacity(handles.len());
            for handle in handles {
                let name = handle.file_name();
                files.push(PickedFile {
                    mime: mime_of(&name).to_string(),
                    data: handle.read().await,
                    name,
                });
            }
            Some(files)
        })
    }))
}

#[cfg(any(target_os = "android", target_arch = "wasm32"))]
pub(crate) fn system_picker() -> Option<FilePicker> {
    None
}

/// Media types by extension: what the dialog filters on, and what a picked file is said to be.
const TYPES: &[(&str, &str)] = &[
    ("png", "image/png"),
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("gif", "image/gif"),
    ("webp", "image/webp"),
    ("bmp", "image/bmp"),
    ("svg", "image/svg+xml"),
    ("heic", "image/heic"),
    ("pdf", "application/pdf"),
    ("json", "application/json"),
    ("zip", "application/zip"),
    ("txt", "text/plain"),
    ("csv", "text/csv"),
    ("html", "text/html"),
    ("md", "text/markdown"),
    ("mp3", "audio/mpeg"),
    ("wav", "audio/wav"),
    ("ogg", "audio/ogg"),
    ("mp4", "video/mp4"),
    ("webm", "video/webm"),
];

/// The media type of a file named `name`, `""` if unknown.
pub(crate) fn mime_of(name: &str) -> &'static str {
    let Some((_, extension)) = name.rsplit_once('.') else {
        return "";
    };
    let extension = extension.to_ascii_lowercase();
    TYPES
        .iter()
        .find(|(e, _)| *e == extension)
        .map_or("", |(_, mime)| mime)
}

/// The extensions to filter the dialog on, `None` for any file: also when `accept` names a type
/// the dialog cannot tell by extension, rather than hide files the server takes.
pub(crate) fn extensions(accept: Option<&str>) -> Option<Vec<String>> {
    let mut extensions = Vec::new();
    for part in accept?.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let part = part.to_ascii_lowercase();
        if let Some(extension) = part.strip_prefix('.') {
            extensions.push(extension.to_string());
            continue;
        }
        let known: Vec<&str> = match part.strip_suffix("/*") {
            Some(group) => TYPES
                .iter()
                .filter(|(_, mime)| mime.split('/').next() == Some(group))
                .map(|(e, _)| *e)
                .collect(),
            None => TYPES
                .iter()
                .filter(|(_, mime)| *mime == part)
                .map(|(e, _)| *e)
                .collect(),
        };
        if known.is_empty() {
            return None;
        }
        extensions.extend(known.into_iter().map(str::to_string));
    }
    (!extensions.is_empty()).then_some(extensions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accept_becomes_extensions() {
        assert_eq!(
            extensions(Some("application/pdf, .TXT")),
            Some(vec!["pdf".to_string(), "txt".to_string()])
        );
        let images = extensions(Some("image/*")).unwrap();
        assert!(images.contains(&"png".to_string()) && images.contains(&"jpeg".to_string()));
        assert_eq!(extensions(None), None);
        assert_eq!(extensions(Some("")), None);
        // a type it cannot tell by extension: any file, rather than hide what the server takes
        assert_eq!(extensions(Some(".pdf,application/x-unknown")), None);
    }

    #[test]
    fn types_by_extension() {
        assert_eq!(mime_of("Receipt.PDF"), "application/pdf");
        assert_eq!(mime_of("photo.jpeg"), "image/jpeg");
        assert_eq!(mime_of("notes"), "");
        assert_eq!(mime_of("archive.tar.xz"), "");
    }
}
