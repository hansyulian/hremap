use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct WindowInfo {
    pub title: String,
    pub wm_class: String,
    // pub wm_class_instance: String,
    pub pid: u32,
}

impl WindowInfo {
    /// Backends report "no focused window" as an all-empty window.
    pub fn into_focused(self) -> Option<WindowInfo> {
        if self.title.is_empty() && self.wm_class.is_empty() && self.pid == 0 {
            None
        } else {
            Some(self)
        }
    }
}
