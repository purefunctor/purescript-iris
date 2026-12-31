#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ForeignBinding {
    pub stable: bool,
    pub receiver_independent: bool,
    pub pure_prefix: usize,
    pub forwarding_arity: Option<usize>,
}
