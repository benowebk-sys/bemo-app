pub use crate::platforms::magnet::MagnetDownloader;
pub use bemo_core::platforms::traits;
pub use bemo_core::platforms::BlueskyDownloader;
pub use bemo_core::platforms::DirectFileDownloader;
pub use bemo_core::platforms::DouyinDownloader;
pub use bemo_core::platforms::GdocsDownloader;
pub use bemo_core::platforms::GenericYtdlpDownloader;
pub use bemo_core::platforms::InstagramDownloader;
pub use bemo_core::platforms::P2pDownloader;
pub use bemo_core::platforms::PinterestDownloader;
pub use bemo_core::platforms::Platform;
pub use bemo_core::platforms::RedditDownloader;
pub use bemo_core::platforms::ThreadsDownloader;
pub use bemo_core::platforms::TikTokDownloader;
pub use bemo_core::platforms::TwitchClipsDownloader;
pub use bemo_core::platforms::TwitterDownloader;
pub use bemo_core::platforms::VimeoDownloader;
pub use bemo_core::platforms::YouTubeDownloader;

pub mod magnet;
pub mod noop;
pub mod twitter;

#[cfg(not(target_os = "android"))]
pub mod bilibili;
#[cfg(not(target_os = "android"))]
pub mod gallerydl;
#[cfg(not(target_os = "android"))]
pub mod generic_ytdlp;
// Ported to bemo-core: bluesky, direct_file, douyin, instagram, pinterest, p2p, reddit, tiktok, twitch, twitter, vimeo, youtube
