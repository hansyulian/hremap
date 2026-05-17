#[derive(Debug)]
pub enum InputActionPath {
    Passthrough,
    Drop,
    RemapCheck,
    Modifier,
}
