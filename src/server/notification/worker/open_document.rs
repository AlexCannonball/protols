use std::sync::Arc;

use async_lsp::lsp_types::DidOpenTextDocumentParams;

use crate::server::state::DocumentVersion;
use crate::server::state::cache::DocumentsGuardExt;
use crate::server::state::source::SourceEntry;

use super::{Notification, Worker};

impl Worker {
    pub(super) async fn open_document(&mut self, params: DidOpenTextDocumentParams) {
        let uri = params.text_document.uri;
        let version = params.text_document.version;
        let content = Arc::new(params.text_document.text);

        {
            let (mut documents, mut sources) = self.state.write_lock_all().await;

            documents.set_dirty(&uri);

            sources.insert(
                uri,
                SourceEntry {
                    version: DocumentVersion(version),
                    content,
                },
            );
        }
    }
}

impl From<DidOpenTextDocumentParams> for Notification {
    fn from(params: DidOpenTextDocumentParams) -> Self {
        Notification::OpenDocument { params }
    }
}
