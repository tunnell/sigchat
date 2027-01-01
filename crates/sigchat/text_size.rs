use std::sync::Arc;

use chat::GlyphStyle;
use locales::t;
use presage_store_pddb::KvBackend;

const DICT_SETTINGS: &str = "sigchat.settings";
const KEY_TEXT_SIZE: &str = "text_size";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TextSize {
    #[default]
    Regular,
    Large,
}

impl TextSize {
    fn to_bytes(self) -> &'static [u8] {
        match self {
            TextSize::Regular => b"regular",
            TextSize::Large => b"large",
        }
    }

    fn from_bytes(v: &[u8]) -> Option<Self> {
        match v {
            b"regular" => Some(TextSize::Regular),
            b"large" => Some(TextSize::Large),
            _ => None,
        }
    }

    fn other(self) -> Self {
        match self {
            TextSize::Regular => TextSize::Large,
            TextSize::Large => TextSize::Regular,
        }
    }

    pub fn glyph_style(self) -> GlyphStyle {
        match self {
            TextSize::Regular => GlyphStyle::Regular,
            TextSize::Large => GlyphStyle::Large,
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            TextSize::Regular => t!("sigchat.text_size.regular", locales::LANG),
            TextSize::Large => t!("sigchat.text_size.large", locales::LANG),
        }
    }
}

pub struct TextSizeSetting {
    backend: Arc<dyn KvBackend>,
    size: Option<TextSize>,
}

impl TextSizeSetting {
    pub fn new(backend: Arc<dyn KvBackend>) -> Self { Self { backend, size: None } }

    pub fn get(&mut self) -> TextSize {
        if let Some(size) = self.size {
            return size;
        }
        match self.backend.get(DICT_SETTINGS, KEY_TEXT_SIZE) {
            Ok(stored) => {
                let size = match stored {
                    Some(v) => TextSize::from_bytes(&v).unwrap_or_else(|| {
                        log::warn!("sigchat/settings: stored text size not recognized; using regular");
                        TextSize::default()
                    }),
                    None => TextSize::default(),
                };
                *self.size.insert(size)
            }
            Err(e) => {
                log::warn!("sigchat/settings: text size read failed ({}); retrying later", e);
                TextSize::default()
            }
        }
    }

    pub fn switch(&mut self) -> TextSize {
        let size = self.get().other();
        self.size = Some(size);
        size
    }

    pub fn save(&self) {
        let Some(size) = self.size else { return };
        if let Err(e) = self.backend.put(DICT_SETTINGS, KEY_TEXT_SIZE, size.to_bytes()) {
            log::warn!("sigchat/settings: text size not saved ({}); it lasts until sigchat closes", e);
        }
    }
}

#[cfg(test)]
mod tests {
    use presage_store_pddb::{MockBackend, NoBackend};

    use super::*;

    fn stored(value: &[u8]) -> TextSizeSetting {
        let backend = MockBackend::new();
        backend.put(DICT_SETTINGS, KEY_TEXT_SIZE, value).unwrap();
        TextSizeSetting::new(Arc::new(backend))
    }

    #[test]
    fn regular_is_the_default() {
        let mut setting = TextSizeSetting::new(Arc::new(MockBackend::new()));
        assert_eq!(setting.get(), TextSize::Regular);
        assert_eq!(setting.get().glyph_style(), GlyphStyle::Regular);
    }

    #[test]
    fn the_choice_survives_a_restart() {
        let backend: Arc<dyn KvBackend> = Arc::new(MockBackend::new());
        for expected in [TextSize::Large, TextSize::Regular] {
            let mut setting = TextSizeSetting::new(backend.clone());
            assert_eq!(setting.switch(), expected);
            setting.save();
            assert_eq!(TextSizeSetting::new(backend.clone()).get(), expected);
        }
    }

    #[test]
    fn the_stored_words_do_not_change() {
        assert_eq!(stored(b"regular").get(), TextSize::Regular);
        assert_eq!(stored(b"large").get(), TextSize::Large);
        assert_eq!(stored(b"large").get().glyph_style(), GlyphStyle::Large);
    }

    #[test]
    fn an_unknown_value_gives_regular() {
        assert_eq!(stored(b"").get(), TextSize::Regular);
        assert_eq!(stored(b"huge").get(), TextSize::Regular);
    }

    #[test]
    fn without_storage_the_choice_lasts_until_the_end() {
        let mut setting = TextSizeSetting::new(Arc::new(NoBackend));
        assert_eq!(setting.get(), TextSize::Regular);
        assert_eq!(setting.size, None);
        assert_eq!(setting.switch(), TextSize::Large);
        setting.save();
        assert_eq!(setting.get(), TextSize::Large);
    }

    #[test]
    fn a_wipe_deletes_the_setting() {
        assert!(crate::is_sigchat_owned_dict(DICT_SETTINGS));
    }
}
