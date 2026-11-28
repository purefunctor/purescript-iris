//! Preparation progress: tokens, `window/workDoneProgress/create`, and late acceptance.
//!
//! Preparation gets the token `iris/startup`. Its creation request is
//! sent without waiting for the editor's answer. Until the editor accepts it, only the latest
//! report and the end message are kept; on acceptance they are sent after the begin message, so
//! begin and end stay balanced even when creation is accepted after preparation ended.

use lsp_server::ResponseError;
use lsp_types::{
    Notification, ProgressNotification, ProgressParams, ProgressToken, Request,
    WorkDoneProgressBegin, WorkDoneProgressCreateParams, WorkDoneProgressCreateRequest,
    WorkDoneProgressEnd, WorkDoneProgressReport,
};
use serde::Serialize;

use crate::outgoing::{EditorConnection, OutgoingPurpose};
use crate::settings::to_value;

const TOKEN: &str = "iris/startup";

#[derive(Default)]
pub(crate) struct Progress {
    supported: bool,
    state: ProgressState,
}

#[derive(Default)]
enum ProgressState {
    #[default]
    Idle,
    Creating {
        begin: WorkDoneProgressBegin,
        latest: Option<WorkDoneProgressReport>,
        end: Option<String>,
    },
    Active,
}

impl Progress {
    pub(crate) fn new(supported: bool) -> Progress {
        Progress { supported, state: ProgressState::Idle }
    }

    pub(crate) fn started(
        &mut self,
        editor: &mut EditorConnection,
        title: String,
        message: String,
    ) {
        if !self.supported {
            return;
        }
        let begin = WorkDoneProgressBegin {
            title,
            cancellable: Some(false),
            message: Some(message),
            percentage: Some(0),
        };
        self.state = ProgressState::Creating { begin, latest: None, end: None };
        let parameters = WorkDoneProgressCreateParams { token: token() };
        let method = WorkDoneProgressCreateRequest::METHOD.as_str();
        editor.request(method, to_value(parameters), OutgoingPurpose::ProgressCreation, None);
    }

    pub(crate) fn report(
        &mut self,
        editor: &EditorConnection,
        message: String,
        percentage: Option<u32>,
    ) {
        let report =
            WorkDoneProgressReport { cancellable: Some(false), message: Some(message), percentage };
        match &mut self.state {
            ProgressState::Creating { latest, end: None, .. } => *latest = Some(report),
            ProgressState::Creating { end: Some(_), .. } | ProgressState::Idle => {}
            ProgressState::Active => notify(editor, WorkDoneProgress::Report(report)),
        }
    }

    pub(crate) fn ended(&mut self, editor: &EditorConnection, message: String) {
        match &mut self.state {
            ProgressState::Creating { end: end @ None, .. } => *end = Some(message),
            ProgressState::Creating { end: Some(_), .. } | ProgressState::Idle => {}
            ProgressState::Active => {
                let end = WorkDoneProgressEnd { message: Some(message) };
                notify(editor, WorkDoneProgress::End(end));
                self.state = ProgressState::Idle;
            }
        }
    }

    /// Handles the editor's answer to the creation request.
    pub(crate) fn created(&mut self, editor: &EditorConnection, result: Result<(), String>) {
        let ProgressState::Creating { begin, latest, end } = &mut self.state else { return };
        if let Err(error) = result {
            tracing::warn!("Failed to create workspace preparation progress: {error}");
            self.state = ProgressState::Idle;
            return;
        }
        notify(editor, WorkDoneProgress::Begin(begin.clone()));
        if let Some(report) = latest.take() {
            notify(editor, WorkDoneProgress::Report(report));
        }
        if let Some(message) = end.take() {
            let end = WorkDoneProgressEnd { message: Some(message) };
            notify(editor, WorkDoneProgress::End(end));
            self.state = ProgressState::Idle;
            return;
        }
        self.state = ProgressState::Active;
    }
}

fn token() -> ProgressToken {
    ProgressToken::String(TOKEN.to_string())
}

pub(crate) fn creation_result(
    result: Result<serde_json::Value, ResponseError>,
) -> Result<(), String> {
    result.map(|_| ()).map_err(|error| format!("{} (jsonrpc error {})", error.message, error.code))
}

/// The `$/progress` payloads for work done progress. Each structure serializes its own `kind`.
#[derive(Serialize)]
#[serde(untagged)]
enum WorkDoneProgress {
    Begin(WorkDoneProgressBegin),
    Report(WorkDoneProgressReport),
    End(WorkDoneProgressEnd),
}

fn notify(editor: &EditorConnection, value: WorkDoneProgress) {
    let parameters = ProgressParams { token: token(), value: to_value(value) };
    editor.notify(ProgressNotification::METHOD.as_str(), to_value(parameters));
}
