use logos::Logos;

#[derive(Clone, Logos, Debug, PartialEq)]
pub enum TagTokens {
    #[token("immutable")]
    #[token("const")]
    Immutable,

    #[token("typed")]
    Typed,

    #[token("no_drop")]
    NoDrop,

    #[token("func")]
    Function,

    #[token("no_shadow")]
    NoShadow,
}

impl TagTokens {
    pub fn implications(&self) -> Vec<TagTokens> {
        match self {
            TagTokens::Function =>
                vec![Self::NoDrop, Self::Immutable],

            _ => vec![self.clone()],
        }
    }
}

