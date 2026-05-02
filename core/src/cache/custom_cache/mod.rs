use std::fmt::Debug;

pub mod cached_message;

pub trait Cacheable: Clone + Debug {
	type Message;
}

#[derive(Copy, Clone, Debug)]
pub struct CustomCache;

impl Default for CustomCache {
    fn default() -> Self {
        Self::new()
    }
}

impl CustomCache {
	pub fn new() -> Self {
		Self {}
	}
}

impl Cacheable for CustomCache {
	type Message = cached_message::CachedMessage;
}


pub trait CacheableMessage {}