use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize_repr, Deserialize_repr)]
#[repr(i16)]
pub enum Length {
    Never = 0,
    OneDay = 1,
    #[default]
    OneWeek = 7,
    OneMonth = 30,
    ThreeMonths = 90,
    SixMonths = 180,
    OneYear = 365,
    Forever = -1,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Options {
    #[serde(rename = "historyLength", alias = "HistoryLength")]
    length: Length,
    #[serde(rename = "historySortNewestFirst", alias = "HistorySortNewestFirst")]
    sort_newest: bool,
}

impl Options {
    pub fn length(&self) -> &Length {
        &self.length
    }

    pub fn set_length(&mut self, value: Length) {
        self.length = value;
    }

    pub fn sort_newest(&self) -> bool {
        self.sort_newest
    }

    pub fn set_sort_newest(&mut self, value: bool) {
        self.sort_newest = value;
    }
}

impl Default for Options {
    fn default() -> Self {
        Self {
            length: Length::OneWeek,
            sort_newest: true,
        }
    }
}
