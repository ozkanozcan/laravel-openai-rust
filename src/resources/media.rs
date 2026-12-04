use serde::Serialize;

use super::resource::{AUDIO, FILES, IMAGES};
use super::{form, handle};
use crate::error::Result;
use crate::request::{FileUpload, Request, segment};
use crate::types::{Deleted, FileObject, ImagesResponse, Page, Transcription};

handle! {
    /// Images. <https://platform.openai.com/docs/api-reference/images>
    Images,
    /// Audio. <https://platform.openai.com/docs/api-reference/audio>
    Audio,
    /// Files. <https://platform.openai.com/docs/api-reference/files>
    Files,
}

impl Images<'_> {
    /// `POST /images/generations`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn generate(&self, params: impl Serialize) -> Result<ImagesResponse> {
        self.client
            .run(Request::post(IMAGES, "generate", "/images/generations").json(params)?)
            .await
    }

    /// `POST /images/edits`, a multipart request with the image to edit.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn edit(&self, image: FileUpload, params: impl Serialize) -> Result<ImagesResponse> {
        self.client
            .run(Request::post(IMAGES, "edit", "/images/edits").multipart(form(params, vec![("image", image)])?))
            .await
    }

    /// `POST /images/edits` with a mask for the area to change.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn edit_with_mask(
        &self,
        image: FileUpload,
        mask: FileUpload,
        params: impl Serialize,
    ) -> Result<ImagesResponse> {
        self.client
            .run(
                Request::post(IMAGES, "edit", "/images/edits")
                    .multipart(form(params, vec![("image", image), ("mask", mask)])?),
            )
            .await
    }

    /// `POST /images/variations`, a multipart request with the source image.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn variation(&self, image: FileUpload, params: impl Serialize) -> Result<ImagesResponse> {
        self.client
            .run(
                Request::post(IMAGES, "variation", "/images/variations")
                    .multipart(form(params, vec![("image", image)])?),
            )
            .await
    }
}

impl Audio<'_> {
    /// `POST /audio/speech`; returns the audio bytes.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails.
    pub async fn speech(&self, params: impl Serialize) -> Result<Vec<u8>> {
        self.client
            .run_bytes(Request::post(AUDIO, "speech", "/audio/speech").json(params)?)
            .await
    }

    /// `POST /audio/transcriptions`, a multipart request with the audio file. With a `response_format`
    /// of `text`, `srt` or `vtt` use [`transcribe_text`](Self::transcribe_text).
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn transcribe(&self, file: FileUpload, params: impl Serialize) -> Result<Transcription> {
        self.client
            .run(
                Request::post(AUDIO, "transcribe", "/audio/transcriptions")
                    .multipart(form(params, vec![("file", file)])?),
            )
            .await
    }

    /// `POST /audio/transcriptions` for the plain text formats (`text`, `srt`, `vtt`).
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails.
    pub async fn transcribe_text(&self, file: FileUpload, params: impl Serialize) -> Result<String> {
        let bytes = self
            .client
            .run_bytes(
                Request::post(AUDIO, "transcribe", "/audio/transcriptions")
                    .multipart(form(params, vec![("file", file)])?),
            )
            .await?;

        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    /// `POST /audio/translations`, a multipart request with the audio file.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn translate(&self, file: FileUpload, params: impl Serialize) -> Result<Transcription> {
        self.client
            .run(
                Request::post(AUDIO, "translate", "/audio/translations").multipart(form(params, vec![("file", file)])?),
            )
            .await
    }
}

impl Files<'_> {
    /// `GET /files`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn list(&self, params: &impl Serialize) -> Result<Page<FileObject>> {
        self.client
            .run(Request::get(FILES, "list", "/files").query(params)?)
            .await
    }

    /// `POST /files`, uploading `file` for `purpose` (`assistants`, `fine-tune`, `batch`, ...).
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn upload(&self, file: FileUpload, purpose: &str) -> Result<FileObject> {
        self.client
            .run(
                Request::post(FILES, "upload", "/files")
                    .multipart(form(serde_json::json!({ "purpose": purpose }), vec![("file", file)])?),
            )
            .await
    }

    /// `GET /files/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn retrieve(&self, id: &str) -> Result<FileObject> {
        self.client
            .run(Request::get(FILES, "retrieve", format!("/files/{}", segment(id))))
            .await
    }

    /// `GET /files/{id}/content`; returns the file bytes.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails.
    pub async fn download(&self, id: &str) -> Result<Vec<u8>> {
        self.client
            .run_bytes(Request::get(
                FILES,
                "download",
                format!("/files/{}/content", segment(id)),
            ))
            .await
    }

    /// `DELETE /files/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn delete(&self, id: &str) -> Result<Deleted> {
        self.client
            .run(Request::delete(FILES, "delete", format!("/files/{}", segment(id))))
            .await
    }
}
