//! saobing-core：无界面核心。三平台共用，界面只做调度与显示。

pub mod paths;
pub mod gguf;
pub mod gpu;
pub mod meta;
pub mod store;
pub mod logs;
pub mod scan;
pub mod srv;
pub mod prompts;
pub mod remote;
pub mod bench;
pub mod fetch;
pub mod install;
pub mod comfy;
pub mod opencode;
pub mod st;
pub mod novel;
pub mod style;
pub mod cast;

pub use paths::Paths;
