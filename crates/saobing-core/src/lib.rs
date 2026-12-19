//! saobing-core：无界面核心。三平台共用，界面只做调度与显示。

pub mod bench;
pub mod cast;
pub mod comfy;
pub mod fetch;
pub mod gguf;
pub mod gpu;
pub mod install;
pub mod logs;
pub mod meta;
pub mod novel;
pub mod opencode;
pub mod paths;
pub mod prompts;
pub mod remote;
pub mod scan;
pub mod srv;
pub mod st;
pub mod store;
pub mod style;

pub use paths::Paths;
