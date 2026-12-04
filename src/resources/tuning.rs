use serde::Serialize;

use super::handle;
use super::resource::{BATCHES, FINE_TUNING};
use crate::builders::ListParams;
use crate::error::Result;
use crate::request::{Request, segment};
use crate::types::{Json, Page};

handle! {
    /// Fine-tuning jobs. <https://platform.openai.com/docs/api-reference/fine-tuning>
    FineTuning,
    /// Batches. <https://platform.openai.com/docs/api-reference/batch>
    Batches,
}

impl FineTuning<'_> {
    /// `POST /fine_tuning/jobs`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn create_job(&self, params: impl Serialize) -> Result<Json> {
        self.client
            .run(Request::post(FINE_TUNING, "create_job", "/fine_tuning/jobs").json(params)?)
            .await
    }

    /// `GET /fine_tuning/jobs`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn list_jobs(&self, params: &ListParams) -> Result<Page> {
        self.client
            .run(Request::get(FINE_TUNING, "list_jobs", "/fine_tuning/jobs").query(params)?)
            .await
    }

    /// `GET /fine_tuning/jobs/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn retrieve_job(&self, id: &str) -> Result<Json> {
        self.client
            .run(Request::get(
                FINE_TUNING,
                "retrieve_job",
                format!("/fine_tuning/jobs/{}", segment(id)),
            ))
            .await
    }

    /// `POST /fine_tuning/jobs/{id}/cancel`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn cancel_job(&self, id: &str) -> Result<Json> {
        self.client
            .run(Request::post(
                FINE_TUNING,
                "cancel_job",
                format!("/fine_tuning/jobs/{}/cancel", segment(id)),
            ))
            .await
    }

    /// `GET /fine_tuning/jobs/{id}/events`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn list_job_events(&self, id: &str, params: &ListParams) -> Result<Page> {
        self.client
            .run(
                Request::get(
                    FINE_TUNING,
                    "list_job_events",
                    format!("/fine_tuning/jobs/{}/events", segment(id)),
                )
                .query(params)?,
            )
            .await
    }

    /// `GET /fine_tuning/jobs/{id}/checkpoints`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn list_job_checkpoints(&self, id: &str, params: &ListParams) -> Result<Page> {
        self.client
            .run(
                Request::get(
                    FINE_TUNING,
                    "list_job_checkpoints",
                    format!("/fine_tuning/jobs/{}/checkpoints", segment(id)),
                )
                .query(params)?,
            )
            .await
    }
}

impl Batches<'_> {
    /// `POST /batches`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn create(&self, params: impl Serialize) -> Result<Json> {
        self.client
            .run(Request::post(BATCHES, "create", "/batches").json(params)?)
            .await
    }

    /// `GET /batches/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn retrieve(&self, id: &str) -> Result<Json> {
        self.client
            .run(Request::get(BATCHES, "retrieve", format!("/batches/{}", segment(id))))
            .await
    }

    /// `POST /batches/{id}/cancel`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn cancel(&self, id: &str) -> Result<Json> {
        self.client
            .run(Request::post(
                BATCHES,
                "cancel",
                format!("/batches/{}/cancel", segment(id)),
            ))
            .await
    }

    /// `GET /batches`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn list(&self, params: &ListParams) -> Result<Page> {
        self.client
            .run(Request::get(BATCHES, "list", "/batches").query(params)?)
            .await
    }
}
