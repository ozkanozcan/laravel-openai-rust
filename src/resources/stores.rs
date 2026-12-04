use serde::Serialize;

use super::handle;
use super::resource::{CONVERSATIONS, VECTOR_STORE_FILE_BATCHES, VECTOR_STORE_FILES, VECTOR_STORES};
use crate::builders::ListParams;
use crate::error::Result;
use crate::request::{Request, segment};
use crate::types::{Deleted, Json, Page};

handle! {
    /// Vector stores (Assistants API v2). Reach files and file batches with
    /// [`files`](VectorStores::files) and [`file_batches`](VectorStores::file_batches).
    /// <https://platform.openai.com/docs/api-reference/vector-stores>
    VectorStores,
    /// Files in a vector store. <https://platform.openai.com/docs/api-reference/vector-stores-files>
    VectorStoreFiles,
    /// File batches of a vector store. <https://platform.openai.com/docs/api-reference/vector-stores-file-batches>
    VectorStoreFileBatches,
    /// Conversations. <https://platform.openai.com/docs/api-reference/conversations>
    Conversations,
}

impl<'a> VectorStores<'a> {
    /// The files of a vector store.
    #[must_use]
    pub fn files(&self) -> VectorStoreFiles<'a> {
        VectorStoreFiles::new(self.client)
    }

    /// The file batches of a vector store.
    #[must_use]
    pub fn file_batches(&self) -> VectorStoreFileBatches<'a> {
        VectorStoreFileBatches::new(self.client)
    }

    /// `POST /vector_stores`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn create(&self, params: impl Serialize) -> Result<Json> {
        self.client
            .run(
                Request::post(VECTOR_STORES, "create", "/vector_stores")
                    .json(params)?
                    .beta(),
            )
            .await
    }

    /// `GET /vector_stores/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn retrieve(&self, id: &str) -> Result<Json> {
        self.client
            .run(Request::get(VECTOR_STORES, "retrieve", format!("/vector_stores/{}", segment(id))).beta())
            .await
    }

    /// `POST /vector_stores/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn modify(&self, id: &str, params: impl Serialize) -> Result<Json> {
        self.client
            .run(
                Request::post(VECTOR_STORES, "modify", format!("/vector_stores/{}", segment(id)))
                    .json(params)?
                    .beta(),
            )
            .await
    }

    /// `DELETE /vector_stores/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn delete(&self, id: &str) -> Result<Deleted> {
        self.client
            .run(Request::delete(VECTOR_STORES, "delete", format!("/vector_stores/{}", segment(id))).beta())
            .await
    }

    /// `GET /vector_stores`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn list(&self, params: &ListParams) -> Result<Page> {
        self.client
            .run(
                Request::get(VECTOR_STORES, "list", "/vector_stores")
                    .query(params)?
                    .beta(),
            )
            .await
    }

    /// `POST /vector_stores/{id}/search`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn search(&self, id: &str, params: impl Serialize) -> Result<Page> {
        self.client
            .run(
                Request::post(
                    VECTOR_STORES,
                    "search",
                    format!("/vector_stores/{}/search", segment(id)),
                )
                .json(params)?
                .beta(),
            )
            .await
    }
}

impl VectorStoreFiles<'_> {
    /// `POST /vector_stores/{store}/files`, attaching an uploaded file.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn create(&self, store: &str, params: impl Serialize) -> Result<Json> {
        self.client
            .run(
                Request::post(
                    VECTOR_STORE_FILES,
                    "create",
                    format!("/vector_stores/{}/files", segment(store)),
                )
                .json(params)?
                .beta(),
            )
            .await
    }

    /// `GET /vector_stores/{store}/files/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn retrieve(&self, store: &str, id: &str) -> Result<Json> {
        self.client
            .run(
                Request::get(
                    VECTOR_STORE_FILES,
                    "retrieve",
                    format!("/vector_stores/{}/files/{}", segment(store), segment(id)),
                )
                .beta(),
            )
            .await
    }

    /// `DELETE /vector_stores/{store}/files/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn delete(&self, store: &str, id: &str) -> Result<Deleted> {
        self.client
            .run(
                Request::delete(
                    VECTOR_STORE_FILES,
                    "delete",
                    format!("/vector_stores/{}/files/{}", segment(store), segment(id)),
                )
                .beta(),
            )
            .await
    }

    /// `GET /vector_stores/{store}/files`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn list(&self, store: &str, params: &ListParams) -> Result<Page> {
        self.client
            .run(
                Request::get(
                    VECTOR_STORE_FILES,
                    "list",
                    format!("/vector_stores/{}/files", segment(store)),
                )
                .query(params)?
                .beta(),
            )
            .await
    }

    /// `GET /vector_stores/{store}/files/{id}/content`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn content(&self, store: &str, id: &str) -> Result<Page> {
        self.client
            .run(
                Request::get(
                    VECTOR_STORE_FILES,
                    "content",
                    format!("/vector_stores/{}/files/{}/content", segment(store), segment(id)),
                )
                .beta(),
            )
            .await
    }
}

impl VectorStoreFileBatches<'_> {
    /// `POST /vector_stores/{store}/file_batches`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn create(&self, store: &str, params: impl Serialize) -> Result<Json> {
        self.client
            .run(
                Request::post(
                    VECTOR_STORE_FILE_BATCHES,
                    "create",
                    format!("/vector_stores/{}/file_batches", segment(store)),
                )
                .json(params)?
                .beta(),
            )
            .await
    }

    /// `GET /vector_stores/{store}/file_batches/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn retrieve(&self, store: &str, id: &str) -> Result<Json> {
        self.client
            .run(
                Request::get(
                    VECTOR_STORE_FILE_BATCHES,
                    "retrieve",
                    format!("/vector_stores/{}/file_batches/{}", segment(store), segment(id)),
                )
                .beta(),
            )
            .await
    }

    /// `POST /vector_stores/{store}/file_batches/{id}/cancel`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn cancel(&self, store: &str, id: &str) -> Result<Json> {
        self.client
            .run(
                Request::post(
                    VECTOR_STORE_FILE_BATCHES,
                    "cancel",
                    format!("/vector_stores/{}/file_batches/{}/cancel", segment(store), segment(id)),
                )
                .beta(),
            )
            .await
    }

    /// `GET /vector_stores/{store}/file_batches/{id}/files`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn list_files(&self, store: &str, id: &str, params: &ListParams) -> Result<Page> {
        self.client
            .run(
                Request::get(
                    VECTOR_STORE_FILE_BATCHES,
                    "list_files",
                    format!("/vector_stores/{}/file_batches/{}/files", segment(store), segment(id)),
                )
                .query(params)?
                .beta(),
            )
            .await
    }
}

impl Conversations<'_> {
    /// `POST /conversations`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn create(&self, params: impl Serialize) -> Result<Json> {
        self.client
            .run(Request::post(CONVERSATIONS, "create", "/conversations").json(params)?)
            .await
    }

    /// `GET /conversations/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn retrieve(&self, id: &str) -> Result<Json> {
        self.client
            .run(Request::get(
                CONVERSATIONS,
                "retrieve",
                format!("/conversations/{}", segment(id)),
            ))
            .await
    }

    /// `POST /conversations/{id}`, to update the metadata.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn update(&self, id: &str, params: impl Serialize) -> Result<Json> {
        self.client
            .run(Request::post(CONVERSATIONS, "update", format!("/conversations/{}", segment(id))).json(params)?)
            .await
    }

    /// `DELETE /conversations/{id}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn delete(&self, id: &str) -> Result<Deleted> {
        self.client
            .run(Request::delete(
                CONVERSATIONS,
                "delete",
                format!("/conversations/{}", segment(id)),
            ))
            .await
    }

    /// `POST /conversations/{id}/items`, adding items to the conversation.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn create_items(&self, id: &str, params: impl Serialize) -> Result<Page> {
        self.client
            .run(
                Request::post(
                    CONVERSATIONS,
                    "create_items",
                    format!("/conversations/{}/items", segment(id)),
                )
                .json(params)?,
            )
            .await
    }

    /// `GET /conversations/{id}/items`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn list_items(&self, id: &str, params: &ListParams) -> Result<Page> {
        self.client
            .run(
                Request::get(
                    CONVERSATIONS,
                    "list_items",
                    format!("/conversations/{}/items", segment(id)),
                )
                .query(params)?,
            )
            .await
    }

    /// `GET /conversations/{id}/items/{item}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn retrieve_item(&self, id: &str, item: &str) -> Result<Json> {
        self.client
            .run(Request::get(
                CONVERSATIONS,
                "retrieve_item",
                format!("/conversations/{}/items/{}", segment(id), segment(item)),
            ))
            .await
    }

    /// `DELETE /conversations/{id}/items/{item}`.
    ///
    /// # Errors
    ///
    /// An [`Error`](crate::Error) when the request fails or the answer cannot be decoded.
    pub async fn delete_item(&self, id: &str, item: &str) -> Result<Json> {
        self.client
            .run(Request::delete(
                CONVERSATIONS,
                "delete_item",
                format!("/conversations/{}/items/{}", segment(id), segment(item)),
            ))
            .await
    }
}
