use crate::types::{declaration::Declaration, selector::SelectorAlternatives};

#[derive(Clone, Debug, PartialEq)]
pub struct Stylesheet<TTagKey, TRelationRole> {
    pub(crate) rules: Vec<Rule<TTagKey, TRelationRole>>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Rule<TTagKey, TRelationRole> {
    pub(crate) selector: SelectorAlternatives<TTagKey, TRelationRole>,
    pub(crate) declarations: Vec<Declaration<TTagKey>>,
}
