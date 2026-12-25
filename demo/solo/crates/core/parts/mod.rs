pub(crate) struct Part { name: String }
impl Part {
    pub(crate) fn new(n: &str) -> Part { Part { name: n.into() } }
    pub(crate) fn name(&self) -> String { format!("<{}>", self.name) }
}
