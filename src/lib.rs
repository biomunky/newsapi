//! Search for articles and news sources with [`NewsAPIClient`](api::NewsAPIClient).
//!
//! Set filters before choosing the endpoint. [`everything`](api::NewsAPIClient::everything)
//! and [`top_headlines`](api::NewsAPIClient::top_headlines) build requests for
//! [`Articles`](payload::article::Articles). Use [`sources`](api::NewsAPIClient::sources)
//! for a list of [`Sources`](payload::source::Sources).
//!
//! # Search for articles
//!
//! Set `NEWSAPI_KEY` in the environment before running the examples.
//!
//! ```no_run
//! use newsapi::{api::NewsAPIClient, payload::article::Articles};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let key = std::env::var("NEWSAPI_KEY")?;
//! let results: Articles = NewsAPIClient::new(key)
//!     .query("solar energy")
//!     .page_size(5)
//!     .everything()
//!     .send_sync()?;
//!
//! for article in results.articles {
//!     println!("{}", article.title.as_deref().unwrap_or(&article.url));
//! }
//! # Ok(())
//! # }
//! ```
//!
//! # List English-language sources asynchronously
//!
//! ```no_run
//! use newsapi::{api::NewsAPIClient, constants::Language, payload::source::Sources};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let key = std::env::var("NEWSAPI_KEY")?;
//!     let results: Sources = NewsAPIClient::new(key)
//!         .language(Language::English)
//!         .sources()
//!         .send_async()
//!         .await?;
//!
//!     for source in results.sources {
//!         println!("{} ({})", source.name, source.id);
//!     }
//!     Ok(())
//! }
//! ```

pub mod api;
pub mod constants;
pub mod error;
pub mod payload;
