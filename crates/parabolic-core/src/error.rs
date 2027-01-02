use crate::{app, human::Privacy, translation};
use std::{
    fmt::{Debug, Display},
    io::{self, ErrorKind},
    string::FromUtf8Error,
};
use url::Url;
use zip::result::ZipError;

pub trait HumanError: Debug + Display {
    fn code(&self) -> String;
    fn description(&self) -> String;
    fn is_reportable(&self) -> bool;
}

#[derive(Debug)]
pub struct Issue {
    clipboard: Option<String>,
    url: Url,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    code: String,
    description: String,
    details: String,
    is_reportable: bool,
}

impl Issue {
    pub fn clipboard(&self) -> Option<&str> {
        self.clipboard.as_deref()
    }

    pub fn url(&self) -> &str {
        self.url.as_str()
    }
}

impl Report {
    pub fn from_platform(error: &impl Display) -> Self {
        let mut details = error.to_string();
        details.redact_home();
        Self {
            code: "OS-001".to_owned(),
            description: translation::_g("Your system could not complete this action."),
            details,
            is_reportable: true,
        }
    }

    pub fn code(&self) -> &str {
        &self.code
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn details(&self) -> &str {
        &self.details
    }

    pub const fn is_reportable(&self) -> bool {
        self.is_reportable
    }

    pub fn issue(&self, debugging_information: &str) -> Issue {
        const URL_LIMIT: usize = 6000;
        let address = format!("{}/new", app::ISSUES_URL);
        let title = format!("[Bug] {}", self.code());
        let url = Url::parse_with_params(
            &address,
            [
                ("template", "bug.yml"),
                ("title", title.as_str()),
                ("error-code", self.code()),
                ("error-details", self.details()),
                ("debugging-info", debugging_information),
            ],
        )
        .expect("the issues URL is invalid");
        if url.as_str().len() <= URL_LIMIT {
            return Issue {
                clipboard: None,
                url,
            };
        }
        Issue {
            clipboard: Some(format!(
                "{debugging_information}\n## Error\n{}\n",
                self.details()
            )),
            url: Url::parse_with_params(
                &address,
                [
                    ("template", "bug.yml"),
                    ("title", title.as_str()),
                    ("error-code", self.code()),
                    (
                        "debugging-info",
                        translation::_g(
                            "The report was copied to your clipboard. Replace this line by pasting it.",
                        )
                        .as_str(),
                    ),
                ],
            )
            .expect("the issues URL is invalid"),
        }
    }
}

impl From<&Self> for Report {
    fn from(report: &Self) -> Self {
        report.clone()
    }
}

impl<E: HumanError + ?Sized> From<&E> for Report {
    fn from(error: &E) -> Self {
        let mut details = error.to_string();
        details.redact_home();
        Self {
            code: error.code(),
            description: error.description(),
            details,
            is_reportable: error.is_reportable(),
        }
    }
}

impl HumanError for ::keyring::Error {
    fn code(&self) -> String {
        "VAULT-001".to_owned()
    }

    fn description(&self) -> String {
        translation::_g("Your system's password storage could not be used.")
    }

    fn is_reportable(&self) -> bool {
        true
    }
}

impl HumanError for FromUtf8Error {
    fn code(&self) -> String {
        "TEXT-001".to_owned()
    }

    fn description(&self) -> String {
        translation::_g("Some text could not be read.")
    }

    fn is_reportable(&self) -> bool {
        true
    }
}

impl HumanError for io::Error {
    fn code(&self) -> String {
        if self.kind() == ErrorKind::PermissionDenied {
            "IO-001".to_owned()
        } else if self.kind() == ErrorKind::StorageFull {
            "IO-002".to_owned()
        } else {
            "IO-003".to_owned()
        }
    }

    fn description(&self) -> String {
        if self.kind() == ErrorKind::PermissionDenied {
            translation::_g("The app does not have permission to use a file or folder.")
        } else if self.kind() == ErrorKind::StorageFull {
            translation::_g("There is not enough free disk space.")
        } else {
            translation::_g("A file or folder could not be read or saved.")
        }
    }

    fn is_reportable(&self) -> bool {
        !matches!(
            self.kind(),
            ErrorKind::PermissionDenied | ErrorKind::StorageFull
        )
    }
}

impl HumanError for reqwest::Error {
    fn code(&self) -> String {
        if self.is_connect() || self.is_timeout() {
            "HTTP-001".to_owned()
        } else {
            "HTTP-002".to_owned()
        }
    }

    fn description(&self) -> String {
        if self.is_connect() || self.is_timeout() {
            translation::_g("Could not connect. Check your internet connection and proxy.")
        } else {
            translation::_g("A request to a website failed.")
        }
    }

    fn is_reportable(&self) -> bool {
        !self.is_connect() && !self.is_timeout()
    }
}

impl HumanError for rusqlite::Error {
    fn code(&self) -> String {
        "SQL-001".to_owned()
    }

    fn description(&self) -> String {
        translation::_g("The app's saved data could not be read or changed.")
    }

    fn is_reportable(&self) -> bool {
        true
    }
}

impl HumanError for semver::Error {
    fn code(&self) -> String {
        "VER-001".to_owned()
    }

    fn description(&self) -> String {
        translation::_g("A version number could not be read.")
    }

    fn is_reportable(&self) -> bool {
        true
    }
}

impl HumanError for serde_json::Error {
    fn code(&self) -> String {
        "JSON-001".to_owned()
    }

    fn description(&self) -> String {
        translation::_g("Some data was not in the expected format.")
    }

    fn is_reportable(&self) -> bool {
        true
    }
}

impl HumanError for ZipError {
    fn code(&self) -> String {
        "ZIP-001".to_owned()
    }

    fn description(&self) -> String {
        translation::_g("A downloaded archive could not be opened.")
    }

    fn is_reportable(&self) -> bool {
        true
    }
}
