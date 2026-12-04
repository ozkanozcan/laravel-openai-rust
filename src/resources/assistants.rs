use serde::Serialize;

use super::handle;
use super::resource::{ASSISTANTS, MESSAGES, RUNS, THREADS};
use crate::builders::ListParams;
use crate::error::Result;
use crate::request::{Request, segment};
use crate::transport::ApiStream;
use crate::types::{Deleted, Json, Page};

handle! {
    /// Assistants, an Assistants API v2 beta resource.
    /// <https://platform.openai.com/docs/api-reference/assistants>
    Assistants,
    /// Threads, an Assistants API v2 beta resource. Reach messages and runs with
    /// [`messages`](Threads::messages) and [`runs`](Threads::runs).
    /// <https://platform.openai.com/docs/api-reference/threads>
    Threads,
    /// Thread messages. <https://platform.openai.com/docs/api-reference/messages>
    Messages,
    /// Thread runs and run steps. <https://platform.openai.com/docs/api-reference/runs>
    Runs,
}

impl Assistants<'_> {
    /// `POST /assistants`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn create(&self, params: impl Serialize) -> Result<Json> {
        self.client
            .run(Request::post(ASSISTANTS, "create", "/assistants").json(params)?.beta())
            .await
    }

    /// `GET /assistants/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn retrieve(&self, id: &str) -> Result<Json> {
        self.client
            .run(Request::get(ASSISTANTS, "retrieve", format!("/assistants/{}", segment(id))).beta())
            .await
    }

    /// `POST /assistants/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn modify(&self, id: &str, params: impl Serialize) -> Result<Json> {
        self.client
            .run(
                Request::post(ASSISTANTS, "modify", format!("/assistants/{}", segment(id)))
                    .json(params)?
                    .beta(),
            )
            .await
    }

    /// `DELETE /assistants/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn delete(&self, id: &str) -> Result<Deleted> {
        self.client
            .run(Request::delete(ASSISTANTS, "delete", format!("/assistants/{}", segment(id))).beta())
            .await
    }

    /// `GET /assistants`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn list(&self, params: &ListParams) -> Result<Page> {
        self.client
            .run(Request::get(ASSISTANTS, "list", "/assistants").query(params)?.beta())
            .await
    }
}

impl<'a> Threads<'a> {
    /// The messages of a thread.
    #[must_use]
    pub fn messages(&self) -> Messages<'a> {
        Messages::new(self.client)
    }

    /// The runs of a thread.
    #[must_use]
    pub fn runs(&self) -> Runs<'a> {
        Runs::new(self.client)
    }

    /// `POST /threads`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn create(&self, params: impl Serialize) -> Result<Json> {
        self.client
            .run(Request::post(THREADS, "create", "/threads").json(params)?.beta())
            .await
    }

    /// `POST /threads/runs`: create a thread and run it in one call.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn create_and_run(&self, params: impl Serialize) -> Result<Json> {
        self.client
            .run(
                Request::post(THREADS, "create_and_run", "/threads/runs")
                    .json(params)?
                    .beta(),
            )
            .await
    }

    /// `GET /threads/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn retrieve(&self, id: &str) -> Result<Json> {
        self.client
            .run(Request::get(THREADS, "retrieve", format!("/threads/{}", segment(id))).beta())
            .await
    }

    /// `POST /threads/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn modify(&self, id: &str, params: impl Serialize) -> Result<Json> {
        self.client
            .run(
                Request::post(THREADS, "modify", format!("/threads/{}", segment(id)))
                    .json(params)?
                    .beta(),
            )
            .await
    }

    /// `DELETE /threads/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn delete(&self, id: &str) -> Result<Deleted> {
        self.client
            .run(Request::delete(THREADS, "delete", format!("/threads/{}", segment(id))).beta())
            .await
    }
}

impl Messages<'_> {
    /// `POST /threads/{thread}/messages`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn create(&self, thread: &str, params: impl Serialize) -> Result<Json> {
        self.client
            .run(
                Request::post(MESSAGES, "create", format!("/threads/{}/messages", segment(thread)))
                    .json(params)?
                    .beta(),
            )
            .await
    }

    /// `GET /threads/{thread}/messages/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn retrieve(&self, thread: &str, id: &str) -> Result<Json> {
        self.client
            .run(
                Request::get(
                    MESSAGES,
                    "retrieve",
                    format!("/threads/{}/messages/{}", segment(thread), segment(id)),
                )
                .beta(),
            )
            .await
    }

    /// `POST /threads/{thread}/messages/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn modify(&self, thread: &str, id: &str, params: impl Serialize) -> Result<Json> {
        self.client
            .run(
                Request::post(
                    MESSAGES,
                    "modify",
                    format!("/threads/{}/messages/{}", segment(thread), segment(id)),
                )
                .json(params)?
                .beta(),
            )
            .await
    }

    /// `DELETE /threads/{thread}/messages/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn delete(&self, thread: &str, id: &str) -> Result<Deleted> {
        self.client
            .run(
                Request::delete(
                    MESSAGES,
                    "delete",
                    format!("/threads/{}/messages/{}", segment(thread), segment(id)),
                )
                .beta(),
            )
            .await
    }

    /// `GET /threads/{thread}/messages`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn list(&self, thread: &str, params: &ListParams) -> Result<Page> {
        self.client
            .run(
                Request::get(MESSAGES, "list", format!("/threads/{}/messages", segment(thread)))
                    .query(params)?
                    .beta(),
            )
            .await
    }
}

impl Runs<'_> {
    /// `POST /threads/{thread}/runs`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn create(&self, thread: &str, params: impl Serialize) -> Result<Json> {
        self.client
            .run(
                Request::post(RUNS, "create", format!("/threads/{}/runs", segment(thread)))
                    .json(params)?
                    .beta(),
            )
            .await
    }

    /// `POST /threads/{thread}/runs` with `stream: true`; yields the run events as JSON.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails before the stream starts.
    pub async fn create_stream(&self, thread: &str, params: impl Serialize) -> Result<ApiStream<Json>> {
        self.client
            .run_stream(
                Request::post(RUNS, "create_stream", format!("/threads/{}/runs", segment(thread)))
                    .json(params)?
                    .streamed()
                    .beta(),
            )
            .await
    }

    /// `GET /threads/{thread}/runs/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn retrieve(&self, thread: &str, id: &str) -> Result<Json> {
        self.client
            .run(
                Request::get(
                    RUNS,
                    "retrieve",
                    format!("/threads/{}/runs/{}", segment(thread), segment(id)),
                )
                .beta(),
            )
            .await
    }

    /// `POST /threads/{thread}/runs/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn modify(&self, thread: &str, id: &str, params: impl Serialize) -> Result<Json> {
        self.client
            .run(
                Request::post(
                    RUNS,
                    "modify",
                    format!("/threads/{}/runs/{}", segment(thread), segment(id)),
                )
                .json(params)?
                .beta(),
            )
            .await
    }

    /// `POST /threads/{thread}/runs/{id}/cancel`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn cancel(&self, thread: &str, id: &str) -> Result<Json> {
        self.client
            .run(
                Request::post(
                    RUNS,
                    "cancel",
                    format!("/threads/{}/runs/{}/cancel", segment(thread), segment(id)),
                )
                .beta(),
            )
            .await
    }

    /// `POST /threads/{thread}/runs/{id}/submit_tool_outputs`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn submit_tool_outputs(&self, thread: &str, id: &str, params: impl Serialize) -> Result<Json> {
        self.client
            .run(
                Request::post(
                    RUNS,
                    "submit_tool_outputs",
                    format!("/threads/{}/runs/{}/submit_tool_outputs", segment(thread), segment(id)),
                )
                .json(params)?
                .beta(),
            )
            .await
    }

    /// `GET /threads/{thread}/runs`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn list(&self, thread: &str, params: &ListParams) -> Result<Page> {
        self.client
            .run(
                Request::get(RUNS, "list", format!("/threads/{}/runs", segment(thread)))
                    .query(params)?
                    .beta(),
            )
            .await
    }

    /// `GET /threads/{thread}/runs/{run}/steps`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn list_steps(&self, thread: &str, run: &str, params: &ListParams) -> Result<Page> {
        self.client
            .run(
                Request::get(
                    RUNS,
                    "list_steps",
                    format!("/threads/{}/runs/{}/steps", segment(thread), segment(run)),
                )
                .query(params)?
                .beta(),
            )
            .await
    }

    /// `GET /threads/{thread}/runs/{run}/steps/{step}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn retrieve_step(&self, thread: &str, run: &str, step: &str) -> Result<Json> {
        self.client
            .run(
                Request::get(
                    RUNS,
                    "retrieve_step",
                    format!(
                        "/threads/{}/runs/{}/steps/{}",
                        segment(thread),
                        segment(run),
                        segment(step)
                    ),
                )
                .beta(),
            )
            .await
    }
}
