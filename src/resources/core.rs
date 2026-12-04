use serde::Serialize;

use super::handle;
use crate::builders::ListParams;
use crate::error::Result;
use crate::request::{Request, segment};
use crate::transport::ApiStream;
use crate::types::{
    ChatCompletion, ChatCompletionChunk, Completion, Deleted, EmbeddingsResponse, Model, ModerationResponse, Page,
    ResponseObject, ResponseStreamEvent,
};

use super::resource::{CHAT, COMPLETIONS, EMBEDDINGS, MODELS, MODERATIONS, RESPONSES};

handle! {
    /// The Responses API. <https://platform.openai.com/docs/api-reference/responses>
    Responses,
    /// Chat completions. <https://platform.openai.com/docs/api-reference/chat>
    Chat,
    /// Legacy completions. <https://platform.openai.com/docs/api-reference/completions>
    Completions,
    /// Embeddings. <https://platform.openai.com/docs/api-reference/embeddings>
    Embeddings,
    /// Models. <https://platform.openai.com/docs/api-reference/models>
    Models,
    /// Moderations. <https://platform.openai.com/docs/api-reference/moderations>
    Moderations,
}

impl Responses<'_> {
    /// `POST /responses`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn create(&self, params: impl Serialize) -> Result<ResponseObject> {
        self.client
            .run(Request::post(RESPONSES, "create", "/responses").json(params)?)
            .await
    }

    /// `POST /responses` with `stream: true`; yields the events as they arrive.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails before the stream starts.
    pub async fn create_stream(&self, params: impl Serialize) -> Result<ApiStream<ResponseStreamEvent>> {
        self.client
            .run_stream(
                Request::post(RESPONSES, "create_stream", "/responses")
                    .json(params)?
                    .streamed(),
            )
            .await
    }

    /// `GET /responses/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn retrieve(&self, id: &str) -> Result<ResponseObject> {
        self.client
            .run(Request::get(
                RESPONSES,
                "retrieve",
                format!("/responses/{}", segment(id)),
            ))
            .await
    }

    /// `DELETE /responses/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn delete(&self, id: &str) -> Result<Deleted> {
        self.client
            .run(Request::delete(
                RESPONSES,
                "delete",
                format!("/responses/{}", segment(id)),
            ))
            .await
    }

    /// `POST /responses/{id}/cancel`, for background responses.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn cancel(&self, id: &str) -> Result<ResponseObject> {
        self.client
            .run(Request::post(
                RESPONSES,
                "cancel",
                format!("/responses/{}/cancel", segment(id)),
            ))
            .await
    }

    /// `GET /responses/{id}/input_items`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn list_input_items(&self, id: &str, params: &ListParams) -> Result<Page> {
        self.client
            .run(
                Request::get(
                    RESPONSES,
                    "list_input_items",
                    format!("/responses/{}/input_items", segment(id)),
                )
                .query(params)?,
            )
            .await
    }
}

impl Chat<'_> {
    /// `POST /chat/completions`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn create(&self, params: impl Serialize) -> Result<ChatCompletion> {
        self.client
            .run(Request::post(CHAT, "create", "/chat/completions").json(params)?)
            .await
    }

    /// `POST /chat/completions` with `stream: true`; yields the chunks as they arrive.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails before the stream starts.
    pub async fn create_stream(&self, params: impl Serialize) -> Result<ApiStream<ChatCompletionChunk>> {
        self.client
            .run_stream(
                Request::post(CHAT, "create_stream", "/chat/completions")
                    .json(params)?
                    .streamed(),
            )
            .await
    }

    /// `GET /chat/completions/{id}`, for stored completions.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn retrieve(&self, id: &str) -> Result<ChatCompletion> {
        self.client
            .run(Request::get(
                CHAT,
                "retrieve",
                format!("/chat/completions/{}", segment(id)),
            ))
            .await
    }

    /// `GET /chat/completions`, for stored completions.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn list(&self, params: &ListParams) -> Result<Page<ChatCompletion>> {
        self.client
            .run(Request::get(CHAT, "list", "/chat/completions").query(params)?)
            .await
    }

    /// `POST /chat/completions/{id}`, to update the metadata of a stored completion.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn update(&self, id: &str, params: impl Serialize) -> Result<ChatCompletion> {
        self.client
            .run(Request::post(CHAT, "update", format!("/chat/completions/{}", segment(id))).json(params)?)
            .await
    }

    /// `DELETE /chat/completions/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn delete(&self, id: &str) -> Result<Deleted> {
        self.client
            .run(Request::delete(
                CHAT,
                "delete",
                format!("/chat/completions/{}", segment(id)),
            ))
            .await
    }

    /// `GET /chat/completions/{id}/messages`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn list_messages(&self, id: &str, params: &ListParams) -> Result<Page> {
        self.client
            .run(
                Request::get(
                    CHAT,
                    "list_messages",
                    format!("/chat/completions/{}/messages", segment(id)),
                )
                .query(params)?,
            )
            .await
    }
}

impl Completions<'_> {
    /// `POST /completions`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn create(&self, params: impl Serialize) -> Result<Completion> {
        self.client
            .run(Request::post(COMPLETIONS, "create", "/completions").json(params)?)
            .await
    }

    /// `POST /completions` with `stream: true`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails before the stream starts.
    pub async fn create_stream(&self, params: impl Serialize) -> Result<ApiStream<Completion>> {
        self.client
            .run_stream(
                Request::post(COMPLETIONS, "create_stream", "/completions")
                    .json(params)?
                    .streamed(),
            )
            .await
    }
}

impl Embeddings<'_> {
    /// `POST /embeddings`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn create(&self, params: impl Serialize) -> Result<EmbeddingsResponse> {
        self.client
            .run(Request::post(EMBEDDINGS, "create", "/embeddings").json(params)?)
            .await
    }
}

impl Models<'_> {
    /// `GET /models`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn list(&self) -> Result<Page<Model>> {
        self.client.run(Request::get(MODELS, "list", "/models")).await
    }

    /// `GET /models/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn retrieve(&self, id: &str) -> Result<Model> {
        self.client
            .run(Request::get(MODELS, "retrieve", format!("/models/{}", segment(id))))
            .await
    }

    /// `DELETE /models/{id}`, for fine-tuned models you own.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn delete(&self, id: &str) -> Result<Deleted> {
        self.client
            .run(Request::delete(MODELS, "delete", format!("/models/{}", segment(id))))
            .await
    }
}

impl Moderations<'_> {
    /// `POST /moderations`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn create(&self, params: impl Serialize) -> Result<ModerationResponse> {
        self.client
            .run(Request::post(MODERATIONS, "create", "/moderations").json(params)?)
            .await
    }
}
