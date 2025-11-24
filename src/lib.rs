pub mod kwp;
mod stream;
pub use stream::handle_stream;
pub mod capabilities;

pub type SStr = std::borrow::Cow<'static, str>;
